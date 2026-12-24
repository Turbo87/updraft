//! Requests the traffic of the Open Glider Network (OGN) from the WeGlide Live API.

mod area;
mod response;

use crate::connectivity::NetworkState;
use crate::driver::DriverHandle;
use crate::modes::NormalMode;
use anyhow::{Context, Result};
use area::{RequestArea, request_areas};
use response::{parse_reports, server_utc};
use std::sync::Arc;
use std::time::Duration;
use tauri::Manager as _;
use tokio::sync::watch;
use tokio::time::Instant;
use updraft_core::{LatLon, OgnTraffic, Topic};
use updraft_geo::BoundingBox;

const LOCATIONS_URL: &str = "https://live.weglide.org/api/locations";
const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const FOREGROUND_INTERVAL: Duration = Duration::from_secs(3);
const BACKGROUND_INTERVAL: Duration = Duration::from_secs(10);

/// Starts and manages the service.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    driver: DriverHandle,
    network: watch::Receiver<NetworkState>,
) {
    let service = Arc::new(OgnService::default());
    app.manage(service.clone());
    service.start(driver, network);
}

/// The inputs from the app that select the area and the rate of the requests.
pub struct OgnService {
    url: String,
    viewport: watch::Sender<Option<BoundingBox>>,
    foreground: watch::Sender<bool>,
}

impl Default for OgnService {
    fn default() -> Self {
        Self {
            url: LOCATIONS_URL.into(),
            viewport: watch::Sender::new(None),
            foreground: watch::Sender::new(true),
        }
    }
}

impl OgnService {
    /// Starts the worker that sends the traffic to the core while the app runs.
    pub fn start(self: Arc<Self>, driver: DriverHandle, network: watch::Receiver<NetworkState>) {
        tauri::async_runtime::spawn(async move {
            let conditions = self.conditions(&driver, network);
            if let Err(error) = self.run(driver, conditions).await {
                tracing::error!(?error, "OGN traffic worker stopped");
            }
        });
    }

    /// Sets whether the pilot sees the app. The requests are less frequent in the background.
    #[cfg(target_os = "android")]
    pub fn set_foreground(&self, foreground: bool) {
        self.foreground.send_replace(foreground);
    }

    /// Forgets the visible part of the map, for example because the map shows a replay.
    ///
    /// Until the map reports it again, the requests cover only the surroundings of the ownship.
    pub fn clear_viewport(&self) {
        self.viewport.send_replace(None);
    }

    #[cfg(test)]
    pub fn has_viewport(&self) -> bool {
        self.viewport.borrow().is_some()
    }

    async fn run(&self, driver: DriverHandle, mut conditions: RequestConditions) -> Result<()> {
        let client = crate::http::client().timeout(REQUEST_TIMEOUT).build()?;
        let mut last_request = None;
        let mut failing = false;
        loop {
            let areas = conditions.wait(last_request).await;
            last_request = Some(Instant::now());
            let mut failed = false;
            for area in areas {
                match self.request(&client, area).await {
                    Ok(traffic) => driver.send(traffic).await?,
                    Err(error) => {
                        // Mobile coverage drops often in flight, so only the first failure is a
                        // warning.
                        if failing {
                            tracing::debug!(?error, "Could not request OGN traffic again");
                        } else {
                            tracing::warn!(?error, "Could not request OGN traffic");
                        }
                        failing = true;
                        failed = true;
                    }
                }
            }
            // One area can fail again and again while the other one works.
            if failing && !failed {
                tracing::info!("OGN traffic is available again");
                failing = false;
            }
        }
    }

    fn conditions(
        &self,
        driver: &DriverHandle,
        network: watch::Receiver<NetworkState>,
    ) -> RequestConditions {
        let (enabled_sender, enabled) = watch::channel(false);
        let (ownship_sender, ownship) = watch::channel(None);
        driver.subscribe(Box::new(move |topic| {
            match topic {
                Topic::Settings(settings) => {
                    enabled_sender.send_replace(settings.ogn_traffic);
                }
                Topic::Instruments(instruments) => {
                    ownship_sender.send_replace(instruments.gps.map(|gps| gps.position));
                }
                _ => {}
            }
            true
        }));
        RequestConditions {
            enabled,
            network,
            viewport: self.viewport.subscribe(),
            ownship,
            foreground: self.foreground.subscribe(),
        }
    }

    async fn request(&self, client: &reqwest::Client, area: RequestArea) -> Result<OgnTraffic> {
        let area = area.to_string().replace('|', "%7C");
        let url = format!("{}?format=json&bbox={area}", self.url);
        let response = client.get(url).send().await?.error_for_status()?;
        let date = response.headers().get(reqwest::header::DATE);
        let date = date.context("OGN response has no `Date` header")?;
        let server_utc = server_utc(date.to_str()?)?;
        let message = "OGN response exceeds size limit";
        let body = crate::http::read_bounded_body(response, MAX_RESPONSE_BYTES, message).await?;
        let reports = parse_reports(&body)?;
        Ok(OgnTraffic {
            server_utc,
            reports,
        })
    }
}

struct RequestConditions {
    enabled: watch::Receiver<bool>,
    network: watch::Receiver<NetworkState>,
    viewport: watch::Receiver<Option<BoundingBox>>,
    ownship: watch::Receiver<Option<LatLon>>,
    foreground: watch::Receiver<bool>,
}

impl RequestConditions {
    /// Waits until the next request is due and returns its areas, which are never empty.
    ///
    /// This also waits while OGN traffic is off, while the network is unavailable, and while
    /// no area is known.
    async fn wait(&mut self, last_request: Option<Instant>) -> Vec<RequestArea> {
        loop {
            let viewport = *self.viewport.borrow_and_update();
            let ownship = *self.ownship.borrow_and_update();
            let areas = request_areas(viewport, ownship);
            let online = *self.network.borrow_and_update() != NetworkState::Unavailable;
            let possible = *self.enabled.borrow_and_update() && online && !areas.is_empty();
            let interval = match *self.foreground.borrow_and_update() {
                true => FOREGROUND_INTERVAL,
                false => BACKGROUND_INTERVAL,
            };
            let due = last_request.map_or_else(Instant::now, |last| last + interval);
            tokio::select! {
                _ = tokio::time::sleep_until(due), if possible => return areas,
                Ok(()) = self.viewport.changed() => {}
                Ok(()) = self.ownship.changed() => {}
                Ok(()) = self.network.changed() => {}
                Ok(()) = self.enabled.changed() => {}
                Ok(()) = self.foreground.changed() => {}
            }
        }
    }
}

/// Sets the visible part of the map, for which the app requests OGN traffic.
///
/// # Errors
///
/// Returns an error if `bounds` is not a valid viewport, and during a replay. The map then shows
/// another area, and a replay has no OGN traffic.
#[tauri::command]
pub fn set_traffic_viewport(
    bounds: [f64; 4],
    _mode: NormalMode,
    service: tauri::State<'_, Arc<OgnService>>,
) -> Result<(), &'static str> {
    let bounds = crate::viewport::viewport(bounds)?;
    service.viewport.send_replace(Some(bounds));
    Ok(())
}

#[cfg(test)]
mod tests;
