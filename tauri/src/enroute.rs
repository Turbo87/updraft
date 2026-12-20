//! The Enroute catalog, the download queue, and the storage of downloaded files.
//!
//! This module does not know the basemap and terrain inventories, because they use it.
//! `data_download` combines them with the catalog and the queue.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;
use tauri::Manager as _;
use time::{Date, macros::format_description};

pub mod catalog;
pub mod commands;
pub mod download;
pub mod queue;
mod regions;
pub mod storage;
pub mod subscriptions;

/// Loads the stored catalog, removes partial downloads, and manages the state of the catalog and
/// the downloads.
///
/// The catalog does not refresh until [`catalog::CatalogService::refresh()`] runs.
pub(crate) fn set_up<R: tauri::Runtime>(app: &tauri::App<R>, data_directory: &Path) {
    let path = data_directory.join("enroute-catalog.json");
    let catalog = Arc::new(catalog::CatalogService::load(path));
    let subscriptions = catalog::commands::CatalogSubscriptions::new(catalog.subscribe());
    app.manage(subscriptions);
    app.manage(catalog);

    if let Err(error) = storage::remove_partial_downloads(data_directory) {
        tracing::warn!(?error, "Could not clean up partial downloads");
    }
    app.manage(commands::DownloadCommands::default());
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntry {
    pub path: &'static str,
    pub country_code: &'static str,
    pub continent: Continent,
    pub size: NonZeroU64,
    #[serde(serialize_with = "serialize_publication_date")]
    pub publication_date: Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Continent {
    Africa,
    Asia,
    Oceania,
    Europe,
    NorthAmerica,
    SouthAmerica,
}

#[derive(Deserialize)]
struct Catalog {
    maps: Vec<Value>,
}

#[derive(Deserialize)]
struct Entry {
    size: NonZeroU64,
    time: String,
}

/// Returns supported basemaps and terrain files in catalog-path order. Unknown paths are omitted.
///
/// Malformed catalog structure, invalid supported entries, and duplicate
/// supported paths return an error. Download locations come from the bundled
/// mapping, not the catalog's base URL.
pub fn parse_catalog(bytes: &[u8]) -> Result<Vec<CatalogEntry>> {
    let catalog: Catalog = serde_json::from_slice(bytes).context("Invalid Enroute catalog")?;
    let mut files = BTreeMap::new();
    for value in catalog.maps {
        let path = value
            .get("path")
            .and_then(Value::as_str)
            .context("Missing Enroute catalog path")?;
        let Some(&(path, country_code, continent)) =
            regions::REGIONS.iter().find(|(known, _, _)| *known == path)
        else {
            continue;
        };
        let entry: Entry = serde_json::from_value(value)
            .with_context(|| format!("Invalid Enroute entry: {path}"))?;
        ensure!(
            entry.time.len() == 8 && entry.time.bytes().all(|byte| byte.is_ascii_digit()),
            "Invalid Enroute date: {path}"
        );
        let publication_date = Date::parse(&entry.time, format_description!("[year][month][day]"))
            .with_context(|| format!("Invalid Enroute date: {path}"))?;
        let file = CatalogEntry {
            path,
            country_code,
            continent,
            size: entry.size,
            publication_date,
        };
        ensure!(
            files.insert(path, file).is_none(),
            "Duplicate Enroute path: {path}"
        );
    }
    Ok(files.into_values().collect())
}

fn serialize_publication_date<S: serde::Serializer>(
    date: &Date,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_str(date)
}

pub fn serialize_timestamp<S: serde::Serializer>(
    time: &SystemTime,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let seconds = match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(duration) => duration.as_secs_f64(),
        Err(error) => -error.duration().as_secs_f64(),
    };
    serializer.serialize_f64(seconds * 1000.)
}

#[cfg(test)]
mod tests;
