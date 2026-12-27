//! Loads the flight of today and the pilot of a glider from the WeGlide Live API.

mod storage;
mod track;

use super::REQUEST_TIMEOUT;
use super::area::RequestArea;
use super::response::{parse_entries, parse_json, server_utc};
use super::status::error_text;
use crate::connectivity::NetworkState;
use crate::modes::NormalMode;
use anyhow::{Context, Result};
use base64::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use storage::TrackStorage;
use tauri::State;
use time::OffsetDateTime;
use tokio::sync::watch;
use tokio::time::Instant;
use track::{TrackPoint, parse_flight_track};
use updraft_core::{LatLon, RadioId, UtcInstant};

const RANKING_URL: &str = "https://live.weglide.org/api/simple_ranking";
const RECORDS_URL: &str = "https://live.weglide.org/api/records";
/// The ranking has only the path of a profile picture on this server.
const PICTURES_URL: &str = "https://files.weglide.org";
/// Each glider needs about 220 bytes.
const MAX_RANKING_BYTES: usize = 1024 * 1024;
/// A profile picture has about 5 kB.
const MAX_PICTURE_BYTES: usize = 128 * 1024;

/// A flight of 9.7 hours has 2.9 MB. The longest flights of a summer day have up to 16 hours.
const MAX_RECORD_BYTES: usize = 8 * 1024 * 1024;
/// A record has up to 0.4 MB with compression, and WeGlide needs up to 5 seconds for it.
const RECORD_TIMEOUT: Duration = Duration::from_secs(30);

/// What WeGlide knows about a glider today.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeglideGlider {
    /// `None` before the first takeoff of the day.
    flight: Option<WeglideFlight>,
    /// `None` if no WeGlide account is linked to the glider.
    pilot: Option<WeglidePilot>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct WeglideFlight {
    takeoff_unix_milliseconds: i64,
    /// The name of the airfield of the takeoff.
    airfield: Option<String>,
    /// The scored distance.
    distance_meters: f64,
    average_speed_meters_per_second: f64,
}

#[derive(Debug, Serialize)]
struct WeglidePilot {
    name: String,
    /// The path of the profile picture for [`load_weglide_picture()`].
    picture: Option<String>,
}

/// The positions of a glider today. WeGlide normally starts a new record for each flight.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeglideFlightTrack {
    /// The current time on the clock of WeGlide, which also gives the times of the points.
    server_unix_milliseconds: i64,
    /// The parts between the gaps in the reception, with the oldest first.
    parts: Vec<Vec<TrackPoint>>,
}

/// A flight track from an earlier request.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredFlightTrack {
    /// The time since the response of WeGlide. It can be negative if the clock of the device went back
    /// since then.
    age_milliseconds: i64,
    track: WeglideFlightTrack,
}

/// The track from a response.
#[derive(Debug)]
struct LoadedTrack {
    /// The time of the response on the clock of WeGlide.
    server_unix_milliseconds: i64,
    /// The time of the response on the clock of this device.
    loaded: UtcInstant,
    parts: Vec<Vec<TrackPoint>>,
}

impl LoadedTrack {
    fn at(self, now: UtcInstant) -> StoredFlightTrack {
        let age_milliseconds = now.unix_milliseconds() - self.loaded.unix_milliseconds();
        // With a negative age, the real one is not known.
        let elapsed = age_milliseconds.max(0);
        let track = WeglideFlightTrack {
            server_unix_milliseconds: self.server_unix_milliseconds + elapsed,
            parts: self.parts,
        };
        StoredFlightTrack {
            age_milliseconds,
            track,
        }
    }
}

/// Requests data about single gliders from WeGlide.
pub struct WeglideClient {
    http: reqwest::Client,
    ranking_url: String,
    pictures_url: String,
    records_url: String,
    tracks: Arc<TrackStorage>,
    network: watch::Receiver<NetworkState>,
}

impl WeglideClient {
    /// Creates a client that stores the flight tracks in the database at `tracks`. It sends no request
    /// for a glider while `network` is [`NetworkState::Unavailable`].
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTP client cannot start.
    pub fn new(network: watch::Receiver<NetworkState>, tracks: PathBuf) -> Result<Self> {
        Ok(Self {
            http: crate::http::client().timeout(REQUEST_TIMEOUT).build()?,
            ranking_url: RANKING_URL.into(),
            pictures_url: PICTURES_URL.into(),
            records_url: RECORDS_URL.into(),
            tracks: Arc::new(TrackStorage::new(tracks)),
            network,
        })
    }

    /// Returns the glider with this address, or `None` if its last position on WeGlide is not in
    /// the area or its entry is unreadable.
    async fn glider(&self, radio_id: RadioId, area: RequestArea) -> Result<Option<WeglideGlider>> {
        let area = area.to_string().replace('|', "%7C");
        let url = format!("{}?bbox={area}", self.ranking_url);
        let message = "WeGlide ranking exceeds size limit";
        let body = self.get(&url, MAX_RANKING_BYTES, message).await?;
        find_glider(&body, radio_id)
    }

    /// Returns the profile picture at this path as a data URL.
    async fn picture(&self, path: &str) -> Result<String> {
        let url = format!("{}/{path}", self.pictures_url);
        let message = "WeGlide profile picture exceeds size limit";
        let body = self.get(&url, MAX_PICTURE_BYTES, message).await?;
        let data = BASE64_STANDARD.encode(body);
        Ok(format!("data:image/jpeg;base64,{data}"))
    }

    /// Returns the flight track of the glider with this address, or `None` if WeGlide has no
    /// positions of today.
    async fn flight_track(&self, radio_id: RadioId) -> Result<Option<WeglideFlightTrack>> {
        let url = format!("{}/{:06X}", self.records_url, radio_id.address());
        let request = self.http.get(url).timeout(RECORD_TIMEOUT);
        let response = request.send().await?.error_for_status()?;
        let received = Instant::now();
        let date = response.headers().get(reqwest::header::DATE);
        let date = date.context("WeGlide record has no `Date` header")?;
        let server_unix_milliseconds = server_utc(date.to_str()?)?.unix_milliseconds();
        let message = "WeGlide record exceeds size limit";
        let body = crate::http::read_bounded_body(response, MAX_RECORD_BYTES, message).await?;
        let parts = parse_flight_track(&body, radio_id)?;
        if parts.is_empty() {
            self.with_tracks(move |tracks| tracks.remove(radio_id))
                .await;
            return Ok(None);
        }

        let stored = self.with_tracks(move |tracks| {
            let now = device_utc();
            // The clock of the device can change during the download.
            let elapsed = received.elapsed().as_millis() as i64;
            let loaded = UtcInstant::from_unix_milliseconds(now.unix_milliseconds() - elapsed);
            let track = LoadedTrack {
                server_unix_milliseconds,
                loaded,
                parts,
            };
            tracks.insert(radio_id, &track, now);
            track.at(now)
        });
        Ok(Some(stored.await.track))
    }

    async fn stored_flight_track(&self, radio_id: RadioId) -> Option<StoredFlightTrack> {
        self.with_tracks(move |tracks| {
            let now = device_utc();
            Some(tracks.get(radio_id, now)?.at(now))
        })
        .await
    }

    /// Runs `action` on a blocking worker, because it reads or writes the database.
    async fn with_tracks<T: Send + 'static>(
        &self,
        action: impl FnOnce(&TrackStorage) -> T + Send + 'static,
    ) -> T {
        let tracks = self.tracks.clone();
        let result = tauri::async_runtime::spawn_blocking(move || action(&tracks)).await;
        result.expect("the storage of the flight tracks does not panic")
    }

    async fn get(&self, url: &str, limit: usize, limit_message: &'static str) -> Result<Vec<u8>> {
        let response = self.http.get(url).send().await?.error_for_status()?;
        crate::http::read_bounded_body(response, limit, limit_message).await
    }
}

fn device_utc() -> UtcInstant {
    UtcInstant::from_offset_date_time(OffsetDateTime::now_utc())
}

/// One glider in the ranking, which has all gliders of today in an area. A glider stays in it at
/// its last position after the contact is lost.
#[derive(Deserialize)]
struct RankedGlider {
    id: String,
    /// The scored distance in kilometers.
    distance: f64,
    /// The average speed in kilometers per hour.
    speed: f64,
    /// The Unix time in seconds.
    takeoff: Option<i64>,
    takeoff_airport: Option<Airport>,
    user: Option<User>,
}

#[derive(Deserialize)]
struct Airport {
    name: String,
}

#[derive(Deserialize)]
struct User {
    name: String,
    image: Option<String>,
}

fn find_glider(ranking: &[u8], radio_id: RadioId) -> Result<Option<WeglideGlider>> {
    let name = "WeGlide ranking";
    let entries: Vec<&RawValue> = parse_json(name, ranking)?;
    let gliders: Vec<RankedGlider> = parse_entries(name, &entries)?;
    let mut gliders = gliders.into_iter();
    let glider = gliders.find(|glider| glider.id.parse() == Ok(radio_id));
    Ok(glider.map(WeglideGlider::from))
}

impl From<RankedGlider> for WeglideGlider {
    fn from(glider: RankedGlider) -> Self {
        let airfield = glider.takeoff_airport.map(|airport| airport.name);
        let flight = glider.takeoff.map(|takeoff| WeglideFlight {
            takeoff_unix_milliseconds: takeoff.saturating_mul(1000),
            airfield,
            distance_meters: glider.distance * 1000.,
            average_speed_meters_per_second: glider.speed / 3.6,
        });
        let pilot = glider.user.map(|user| WeglidePilot {
            name: user.name.trim().to_owned(),
            picture: user.image,
        });
        Self { flight, pilot }
    }
}

/// Loads the flight of today and the pilot of the glider with this address.
///
/// The position is the last known one of the glider. The request contains only an area around it.
/// The result is `null` if WeGlide does not know the glider, and without a network.
///
/// # Errors
///
/// Returns an error if the position is not valid, if the request fails, and during a replay,
/// which shows another day.
#[tauri::command]
pub async fn load_weglide_glider(
    radio_id: RadioId,
    latitude_degrees: f64,
    longitude_degrees: f64,
    _mode: NormalMode,
    client: State<'_, WeglideClient>,
) -> Result<Option<WeglideGlider>, &'static str> {
    if !(-90. ..=90.).contains(&latitude_degrees) || !(-180. ..=180.).contains(&longitude_degrees) {
        return Err("Invalid position");
    }
    if *client.network.borrow() == NetworkState::Unavailable {
        return Ok(None);
    }
    let area = RequestArea::around_position(LatLon {
        latitude_degrees,
        longitude_degrees,
    });
    client.glider(radio_id, area).await.map_err(|error| {
        let error = error_text(error);
        tracing::warn!(error, "Could not load a glider from WeGlide");
        "Could not load the glider from WeGlide"
    })
}

/// Loads the positions of today of the glider with this address.
///
/// The result is `null` if WeGlide has no positions.
///
/// # Errors
///
/// Returns an error if the request fails, without a network, and during a replay, which shows another
/// day.
#[tauri::command]
pub async fn load_weglide_flight_track(
    radio_id: RadioId,
    _mode: NormalMode,
    client: State<'_, WeglideClient>,
) -> Result<Option<WeglideFlightTrack>, &'static str> {
    if *client.network.borrow() == NetworkState::Unavailable {
        return Err("No network");
    }
    client.flight_track(radio_id).await.map_err(|error| {
        let error = error_text(error);
        tracing::warn!(error, "Could not load a flight track from WeGlide");
        "Could not load the flight track from WeGlide"
    })
}

/// Returns the last loaded flight track of the glider with this address, without a request.
///
/// The result is `null` if there is no track from the last 6 hours. The shell keeps the tracks of up to
/// 50 gliders. An answer without positions deletes the track.
///
/// # Errors
///
/// Returns an error during a replay, which shows another day.
#[tauri::command]
pub async fn stored_weglide_flight_track(
    radio_id: RadioId,
    _mode: NormalMode,
    client: State<'_, WeglideClient>,
) -> Result<Option<StoredFlightTrack>, &'static str> {
    Ok(client.stored_flight_track(radio_id).await)
}

/// Loads a profile picture as a data URL. `path` is the one from [`load_weglide_glider()`].
///
/// # Errors
///
/// Returns an error if the request fails, and during a replay.
#[tauri::command]
pub async fn load_weglide_picture(
    path: String,
    _mode: NormalMode,
    client: State<'_, WeglideClient>,
) -> Result<String, &'static str> {
    client.picture(&path).await.map_err(|error| {
        let error = error_text(error);
        tracing::warn!(error, "Could not load a profile picture from WeGlide");
        "Could not load the profile picture from WeGlide"
    })
}

#[cfg(test)]
mod tests;
