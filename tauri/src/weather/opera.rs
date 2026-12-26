//! Requests to the open radar data of EUMETNET OPERA.

use super::images::{ImageTile, TileImage};
use super::source::is_not_found;
use super::tiles::Tile;
use anyhow::{Context, Result, ensure};
use reqwest::StatusCode;
use reqwest::header::{ETAG, HeaderValue, IF_MATCH, RANGE};
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::{Arc, Mutex};
use time::{Duration, OffsetDateTime};
use tokio::sync::OnceCell;
use updraft_core::LatLon;
use updraft_geo::BoundingBox;
use updraft_opera::{Block, HEADER_BYTES, Layout, MapTile, blocks_around, visible_blocks};

/// The servers with the same files. The app uses the second one when the first one fails.
const HOSTS: [&str; 2] = [
    "https://s3.r1.cloud.eumetsat.int/openradar-24h",
    "https://object-store.os-api.cci1.ecmwf.int/openradar-24h-backup",
];
const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);
/// The largest blocks of the measured files had about 230 kB.
const MAX_BLOCK_BYTES: usize = 2 * 1024 * 1024;
/// The time between two images of the server.
const INTERVAL: Duration = Duration::minutes(5);
/// The time between two images that load while the weather view is closed, to need less data.
const BACKGROUND_INTERVAL: Duration = Duration::minutes(10);
/// An image is never available earlier than this after its time.
const MIN_DELAY: Duration = Duration::minutes(4);
/// The age up to which the app looks for the newest image.
const MAX_NEWEST_AGE: Duration = Duration::hours(1);
/// The maximum number of files in memory.
///
/// The slider has 13 images. The others are newer images and attempts for images that are not
/// available yet.
const MAX_FILES: usize = 40;

/// A client for the composite of the maximum reflectivity (`DBZH`).
#[derive(Clone)]
pub struct Opera {
    client: reqwest::Client,
    hosts: Arc<[String]>,
    /// The files with a known layout. Each cell is empty until its first request succeeds.
    files: Arc<Mutex<BTreeMap<OffsetDateTime, Arc<OnceCell<File>>>>>,
}

/// One version of a file on one server.
#[derive(Debug)]
struct File {
    url: String,
    etag: HeaderValue,
    layout: Layout,
}

impl Opera {
    pub fn new() -> Result<Self> {
        Self::with_hosts(HOSTS.map(String::from).into())
    }

    pub fn with_hosts(hosts: Arc<[String]>) -> Result<Self> {
        let client = crate::http::client().timeout(REQUEST_TIMEOUT).build()?;
        Ok(Self {
            client,
            hosts,
            files: Arc::default(),
        })
    }

    /// Looks for the newest image of the past hour.
    ///
    /// The server has no index of its images, so this requests the possible files, the newest one
    /// first. While the weather view is closed, it looks only for an image every 10 minutes.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no such image, or if a request fails for another reason than a
    /// missing file.
    pub async fn newest_time(&self, view_open: bool) -> Result<OffsetDateTime> {
        let interval = match view_open {
            true => INTERVAL,
            false => BACKGROUND_INTERVAL,
        };
        let now = OffsetDateTime::now_utc();
        let mut time = floor(now - MIN_DELAY, interval);
        while now - time <= MAX_NEWEST_AGE {
            match self.file(time).await {
                Ok(_) => return Ok(time),
                Err(error) if is_not_found(&error) => time -= interval,
                Err(error) => return Err(error),
            }
        }
        anyhow::bail!("OPERA has no image of the past hour")
    }

    /// Requests one block and [reduces](updraft_opera::reduce) it.
    pub async fn tile(&self, ImageTile { time, tile }: ImageTile) -> Result<TileImage> {
        let block = Block::new(tile.x, tile.y).context("OPERA has no such block")?;
        let file = self.file(time).await?;
        let reduced = self.block(&file, block).await;
        if reduced.is_err() {
            // The server can have replaced the file, so the next request reads the layout again.
            self.files().remove(&time);
        }
        reduced
    }

    async fn block(&self, file: &OnceCell<File>, block: Block) -> Result<TileImage> {
        let file = file.get().context("OPERA file has no layout")?;
        let range = file.layout.byte_range(block);
        let compressed = match range.is_empty() {
            true => Vec::new(),
            false => {
                let etag = Some(&file.etag);
                let (bytes, _) = self.get(&file.url, range.clone(), etag).await?;
                let complete = bytes.len() as u64 == range.end - range.start;
                ensure!(complete, "OPERA block is incomplete");
                bytes
            }
        };
        let reduce = move || updraft_opera::reduce(&compressed);
        let bytes = tauri::async_runtime::spawn_blocking(reduce).await??;
        let media_type = "application/zlib".into();
        Ok(TileImage { media_type, bytes })
    }

    /// Returns the file of this time after the request for its layout.
    async fn file(&self, time: OffsetDateTime) -> Result<Arc<OnceCell<File>>> {
        let file = {
            let mut files = self.files();
            let file = files.entry(time).or_default().clone();
            while files.len() > MAX_FILES {
                files.pop_first();
            }
            file
        };
        file.get_or_try_init(|| self.request_file(time)).await?;
        Ok(file)
    }

    /// Requests the layout from the first host that has the file.
    ///
    /// If no host has it, the error is [not found](is_not_found) also when only one host answered.
    async fn request_file(&self, time: OffsetDateTime) -> Result<File> {
        let path = path(time);
        let mut failure = None;
        for host in &*self.hosts {
            let url = format!("{host}/{path}");
            match self.request_layout(&url).await {
                Ok((layout, etag)) => return Ok(File { url, etag, layout }),
                Err(error) => {
                    if !is_not_found(&error) {
                        tracing::debug!(?error, url, "Could not load the layout of an OPERA file");
                    }
                    if failure.is_none() || is_not_found(&error) {
                        failure = Some(error);
                    }
                }
            }
        }
        Err(failure.context("OPERA has no hosts")?)
    }

    async fn request_layout(&self, url: &str) -> Result<(Layout, HeaderValue)> {
        let (header, etag) = self.get(url, 0..HEADER_BYTES, None).await?;
        let etag = etag.context("OPERA response has no version")?;
        Ok((Layout::parse(&header)?, etag))
    }

    /// Requests a part of a file, and returns it with the version of the file.
    ///
    /// The request fails if the server has another version than `etag`.
    async fn get(
        &self,
        url: &str,
        range: Range<u64>,
        etag: Option<&HeaderValue>,
    ) -> Result<(Vec<u8>, Option<HeaderValue>)> {
        let range = format!("bytes={}-{}", range.start, range.end - 1);
        let mut request = self.client.get(url).header(RANGE, range);
        if let Some(etag) = etag {
            request = request.header(IF_MATCH, etag);
        }
        let response = request.send().await?.error_for_status()?;
        let partial = response.status() == StatusCode::PARTIAL_CONTENT;
        ensure!(partial, "OPERA server does not support range requests");
        let etag = response.headers().get(ETAG).cloned();
        let message = "OPERA response exceeds size limit";
        let body = crate::http::read_bounded_body(response, MAX_BLOCK_BYTES, message).await?;
        Ok((body, etag))
    }

    fn files(&self) -> std::sync::MutexGuard<'_, BTreeMap<OffsetDateTime, Arc<OnceCell<File>>>> {
        self.files.lock().expect("no code panics with this lock")
    }

    pub fn tiles_around(ownship: LatLon) -> Vec<Tile> {
        let LatLon {
            latitude_degrees,
            longitude_degrees,
        } = ownship;
        let ownship = updraft_geo::LatLon::from_degrees(latitude_degrees, longitude_degrees);
        tiles(blocks_around(ownship))
    }

    pub fn visible_tiles(viewport: BoundingBox) -> Vec<Tile> {
        tiles(visible_blocks(viewport))
    }

    /// Renders the Web Mercator map tile `tile` from the blocks that `bytes` returns.
    ///
    /// Returns `None` if the tile contains no loaded block, or if its zoom level is not supported.
    ///
    /// # Errors
    ///
    /// Returns an error if a block is damaged.
    pub fn render(
        tile: Tile,
        bytes: impl Fn(Tile) -> Option<Vec<u8>>,
    ) -> Result<Option<TileImage>> {
        let Some(tile) = MapTile::new(tile.zoom, tile.x, tile.y) else {
            return Ok(None);
        };
        let bytes = updraft_opera::render(tile, |block| bytes(block_tile(block)))?;
        let media_type = String::from("image/png");
        Ok(bytes.map(|bytes| TileImage { media_type, bytes }))
    }
}

fn tiles(blocks: Vec<Block>) -> Vec<Tile> {
    blocks.into_iter().map(block_tile).collect()
}

fn block_tile(block: Block) -> Tile {
    Tile {
        zoom: 0,
        x: block.column(),
        y: block.row(),
    }
}

/// Returns the last multiple of `interval` that is not after `time`.
fn floor(time: OffsetDateTime, interval: Duration) -> OffsetDateTime {
    let rest = time.unix_timestamp().rem_euclid(interval.whole_seconds());
    let time = time - Duration::seconds(rest);
    time.replace_nanosecond(0).expect("0 is a valid nanosecond")
}

/// Returns the path of a file, such as
/// `2026/12/20/OPERA/COMP/OPERA@20261220T1005@0@DBZH.tiff`.
fn path(time: OffsetDateTime) -> String {
    let (year, month, day) = time.to_calendar_date();
    let month = u8::from(month);
    let (hour, minute, _) = time.to_hms();
    format!(
        "{year}/{month:02}/{day:02}/OPERA/COMP/\
         OPERA@{year}{month:02}{day:02}T{hour:02}{minute:02}@0@DBZH.tiff"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn names_the_file_of_a_time() {
        let path = path(datetime!(2026-01-02 03:05 UTC));
        assert_eq!(
            path,
            "2026/01/02/OPERA/COMP/OPERA@20260102T0305@0@DBZH.tiff"
        );
    }

    #[test]
    fn rounds_times_down() {
        let time = datetime!(2026-12-20 10:19:59.5 UTC);
        assert_eq!(floor(time, INTERVAL), datetime!(2026-12-20 10:15 UTC));
        assert_eq!(
            floor(time, BACKGROUND_INTERVAL),
            datetime!(2026-12-20 10:10 UTC)
        );
        let exact = datetime!(2026-12-20 10:20 UTC);
        assert_eq!(floor(exact, BACKGROUND_INTERVAL), exact);
    }
}
