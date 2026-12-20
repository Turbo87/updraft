//! Requests to the EUMETView map service of EUMETSAT.

use super::images::{ImageTile, TileImage};
use anyhow::{Context, Result, ensure};
use reqwest::header::CONTENT_TYPE;
use std::time::Duration;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const URL: &str = "https://view.eumetsat.int/geoserver";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
/// The width and the height of a tile in pixels.
const TILE_SIZE: u32 = 512;

/// A client for the visible light layer of the Meteosat Third Generation satellites.
#[derive(Clone)]
pub struct Eumetview {
    client: reqwest::Client,
    url: String,
    /// The maximum duration of a request.
    pub timeout: Duration,
}

impl Eumetview {
    pub fn new() -> Result<Self> {
        Self::with_url(URL.into())
    }

    pub fn with_url(url: String) -> Result<Self> {
        let client = crate::http::client().build()?;
        let timeout = REQUEST_TIMEOUT;
        Ok(Self {
            client,
            url,
            timeout,
        })
    }

    /// Requests the time of the newest image.
    pub async fn newest_time(&self) -> Result<OffsetDateTime> {
        let url = format!(
            "{}/mtg_fd/vis06_hrfi/ows?service=WMS&version=1.3.0&request=GetCapabilities",
            self.url
        );
        let (_, body) = self.get(url).await?;
        parse_newest_time(std::str::from_utf8(&body)?)
    }

    /// Requests one tile.
    ///
    /// The server answers with an HTTP error if it does not have the image of this time. The
    /// request always contains the time, because the server can otherwise send an image that is
    /// months old.
    pub async fn tile(&self, ImageTile { time, tile }: ImageTile) -> Result<TileImage> {
        let [west, south, east, north] = tile.projected_edges();
        let url = format!(
            "{}/wms?service=WMS&version=1.3.0&request=GetMap&layers=mtg_fd:vis06_hrfi&styles=\
             &crs=EPSG:3857&bbox={west},{south},{east},{north}&width={TILE_SIZE}\
             &height={TILE_SIZE}&format=image/jpeg&time={}",
            self.url,
            request_time(time)
        );
        let (media_type, bytes) = self.get(url).await?;
        // The server can send an error message as XML with the status 200.
        let image = media_type.starts_with("image/");
        ensure!(image, "EUMETView sent `{media_type}` instead of an image");
        Ok(TileImage { media_type, bytes })
    }

    /// Returns the media type and the body of a successful response.
    async fn get(&self, url: String) -> Result<(String, Vec<u8>)> {
        let request = self.client.get(url).timeout(self.timeout);
        let response = request.send().await?.error_for_status()?;
        let media_type = response.headers().get(CONTENT_TYPE);
        let media_type = media_type.context("EUMETView response has no media type")?;
        let media_type = media_type.to_str()?.to_owned();
        let message = "EUMETView response exceeds size limit";
        let body = crate::http::read_bounded_body(response, MAX_RESPONSE_BYTES, message).await?;
        Ok((media_type, body))
    }
}

/// Returns whether a request failed without a response from the server.
pub fn is_unreachable(error: &anyhow::Error) -> bool {
    let error = error.downcast_ref::<reqwest::Error>();
    error.is_some_and(|error| error.status().is_none())
}

/// Returns whether a request had no complete response in time.
pub fn is_timeout(error: &anyhow::Error) -> bool {
    let error = error.downcast_ref::<reqwest::Error>();
    error.is_some_and(reqwest::Error::is_timeout)
}

/// Reads the default of the time dimension, which is the newest time.
fn parse_newest_time(capabilities: &str) -> Result<OffsetDateTime> {
    let dimension = capabilities
        .split_once(r#"<Dimension name="time""#)
        .and_then(|(_, rest)| rest.split_once('>'));
    let (attributes, _) = dimension.context("EUMETView layer has no time")?;
    let time = attributes
        .split_once(r#"default=""#)
        .and_then(|(_, rest)| rest.split_once('"'));
    let (time, _) = time.context("EUMETView layer has no newest time")?;
    OffsetDateTime::parse(time, &Rfc3339).context("Invalid EUMETView time")
}

/// Formats a UTC time such as `2026-12-19T12:10:00Z`.
fn request_time(time: OffsetDateTime) -> String {
    let (hour, minute, second) = time.to_hms();
    format!("{}T{hour:02}:{minute:02}:{second:02}Z", time.date())
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok_eq};
    use time::macros::datetime;

    #[test]
    fn reads_the_newest_time() {
        let capabilities = r#"<Dimension name="time" default="2026-12-19T21:50:00Z" units="ISO8601" nearestValue="1">2024-09-16T02:40:00.000Z/2026-12-19T21:50:00.000Z/PT10M</Dimension>"#;
        let time = datetime!(2026-12-19 21:50 UTC);
        assert_ok_eq!(parse_newest_time(capabilities), time);
        assert_eq!(request_time(time), "2026-12-19T21:50:00Z");

        for invalid in [
            "",
            r#"<Dimension name="time">"#,
            r#"<Dimension name="time" default="now">"#,
            r#"<Dimension name="elevation" default="2026-12-19T21:50:00Z">"#,
        ] {
            assert_err!(parse_newest_time(invalid), "{invalid}");
        }
    }
}
