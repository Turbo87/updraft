//! Loads the flight of today and the pilot of a glider from the WeGlide Live API.

use super::REQUEST_TIMEOUT;
use super::area::RequestArea;
use super::status::error_text;
use crate::connectivity::NetworkState;
use crate::modes::NormalMode;
use anyhow::{Result, anyhow};
use base64::prelude::*;
use serde::{Deserialize, Serialize};
use tauri::State;
use tokio::sync::watch;
use updraft_core::{LatLon, RadioId};

const RANKING_URL: &str = "https://live.weglide.org/api/simple_ranking";
/// The ranking has only the path of a profile picture on this server.
const PICTURES_URL: &str = "https://files.weglide.org";
/// Each glider needs about 220 bytes.
const MAX_RANKING_BYTES: usize = 1024 * 1024;
/// A profile picture has about 5 kB.
const MAX_PICTURE_BYTES: usize = 128 * 1024;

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

/// Requests data about single gliders from WeGlide.
pub struct WeglideClient {
    http: reqwest::Client,
    ranking_url: String,
    pictures_url: String,
    network: watch::Receiver<NetworkState>,
}

impl WeglideClient {
    /// Creates a client that sends no request for a glider while `network` is
    /// [`NetworkState::Unavailable`].
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTP client cannot start.
    pub fn new(network: watch::Receiver<NetworkState>) -> Result<Self> {
        Ok(Self {
            http: crate::http::client().timeout(REQUEST_TIMEOUT).build()?,
            ranking_url: RANKING_URL.into(),
            pictures_url: PICTURES_URL.into(),
            network,
        })
    }

    /// Returns the glider with this address, or `None` if its last position on WeGlide is not in
    /// the area.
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

    async fn get(&self, url: &str, limit: usize, limit_message: &'static str) -> Result<Vec<u8>> {
        let response = self.http.get(url).send().await?.error_for_status()?;
        crate::http::read_bounded_body(response, limit, limit_message).await
    }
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
    let gliders: Vec<RankedGlider> = serde_json::from_slice(ranking).map_err(|error| {
        // The text of the error can contain a value, such as the name of a pilot.
        let (line, column) = (error.line(), error.column());
        anyhow!("Invalid WeGlide ranking at line {line} column {column}")
    })?;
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
