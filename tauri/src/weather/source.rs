//! The servers that deliver the images of the layers.

use super::VisibleMap;
use super::eumetview::Eumetview;
use super::images::{ImageTile, TileImage};
use super::opera::Opera;
use super::tiles::{self, Tile};
use anyhow::Result;
use reqwest::StatusCode;
use std::time::Duration;
use time::OffsetDateTime;
use updraft_core::LatLon;

/// The source of one layer with its own tile grid.
#[derive(Clone)]
pub enum Source {
    Eumetview(Eumetview),
    Opera(Opera),
}

impl Source {
    /// Returns the time between two requests for the time of the newest image.
    pub fn check_interval(&self, view_open: bool) -> Duration {
        match self {
            Self::Opera(_) if view_open => Duration::from_secs(60),
            _ => Duration::from_secs(5 * 60),
        }
    }

    /// Requests the time of the newest image.
    pub async fn newest_time(&self, view_open: bool) -> Result<OffsetDateTime> {
        match self {
            Self::Eumetview(eumetview) => eumetview.newest_time().await,
            Self::Opera(opera) => opera.newest_time(view_open).await,
        }
    }

    pub async fn tile(&self, tile: ImageTile) -> Result<TileImage> {
        match self {
            Self::Eumetview(eumetview) => eumetview.tile(tile).await,
            Self::Opera(opera) => opera.tile(tile).await,
        }
    }

    /// Returns the tiles that cover about 300 km in each direction, from the ownship outward.
    ///
    /// The list does not show the exact position.
    pub fn tiles_around(&self, ownship: LatLon) -> Vec<Tile> {
        match self {
            Self::Eumetview(_) => tiles::tiles_around(ownship),
            Self::Opera(_) => Opera::tiles_around(ownship),
        }
    }

    /// Returns the tiles that cover the visible map, from its center outward.
    ///
    /// The list is empty for a map outside the area of the source.
    pub fn visible_tiles(&self, map: VisibleMap) -> Vec<Tile> {
        match self {
            Self::Eumetview(_) => tiles::visible_tiles(map.bounds, map.zoom),
            Self::Opera(_) => Opera::visible_tiles(map.bounds),
        }
    }

    /// Returns the west, south, east, and north edge of a tile in degrees.
    pub fn bounds(&self, tile: Tile) -> [f64; 4] {
        match self {
            Self::Eumetview(_) => tile.bounds(),
            Self::Opera(_) => Opera::bounds(tile),
        }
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

/// Returns whether the server does not have the requested file.
pub fn is_not_found(error: &anyhow::Error) -> bool {
    let error = error.downcast_ref::<reqwest::Error>();
    error.and_then(reqwest::Error::status) == Some(StatusCode::NOT_FOUND)
}
