//! Canonical waypoint data imported from CUP and CUPX sources.

use seeyou_cup::CupFile;
use seeyou_cupx::{CupxFile, Warning as CupxWarning};
use std::collections::HashSet;
use std::io::{Read, Seek};
use std::sync::Arc;
use updraft_geo::LatLon;
use updraft_units::{Length, MslAltitude};

pub use seeyou_cup::WaypointStyle as WaypointKind;

#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint {
    pub name: String,
    pub frequency: String,
    pub notes: String,
    pub position: LatLon,
    pub kind: WaypointKind,
    /// The elevation from the file, or `None` if the file has no valid elevation.
    pub elevation: Option<MslAltitude>,
    /// The terrain elevation that [replaces](terrain_replacement) [`Self::elevation`], if any.
    pub terrain_elevation: Option<MslAltitude>,
    /// The runway direction in degrees, or `None` if it is unknown.
    ///
    /// The directions 0 and 360 both mean north. The direction 0 occurs only with a runway length
    /// above zero.
    pub runway_direction: Option<u16>,
    pub runway_length: Option<Length>,
    pub runway_width: Option<Length>,
    /// The names of the images of the waypoint, in the order of the file.
    ///
    /// Each image is in the CUPX file, and [`read_cupx_image()`] reads it. This is empty for a
    /// waypoint from a CUP file, because a CUP file contains no images.
    pub images: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaypointWarning {
    /// The line in the CUP file, or in the CUP data of a CUPX file. The first line is 1.
    pub line: Option<u64>,
    pub message: String,
}

impl Waypoint {
    /// Returns the terrain elevation if it replaces the elevation from the file, else the elevation
    /// from the file.
    ///
    /// Returns `None` if the file has no elevation and there is no terrain data at the waypoint.
    pub fn effective_elevation(&self) -> Option<MslAltitude> {
        self.terrain_elevation.or(self.elevation)
    }
}

/// One source's accepted waypoints and import diagnostics.
#[derive(Clone, Debug, PartialEq)]
pub struct WaypointDataset {
    waypoints: Vec<Waypoint>,
    warnings: Vec<WaypointWarning>,
}

#[derive(Debug, thiserror::Error)]
pub enum WaypointImportError {
    #[error(transparent)]
    Cup(#[from] seeyou_cup::Error),
    #[error(transparent)]
    Cupx(#[from] seeyou_cupx::Error),
    #[error("The file contains no valid waypoints")]
    Empty,
}

impl WaypointDataset {
    /// Imports the waypoints and warnings from a CUP file.
    pub fn from_cup(bytes: &[u8]) -> Result<Self, WaypointImportError> {
        let (cup, warnings) = CupFile::from_reader(bytes)?;
        let warnings = warnings.into_iter().map(|warning| WaypointWarning {
            line: warning.line(),
            message: warning.message().to_owned(),
        });
        Self::new(cup.waypoints, warnings.collect())
    }

    /// Imports the waypoints and warnings from a CUPX file.
    ///
    /// This reads the names of the images, but not the images themselves, so it is fast for a large
    /// [`File`] too. It ignores references to images that are not in the file. A file without images
    /// gives no warning. An image archive that cannot be opened gives a warning, because the waypoints
    /// are still valid.
    ///
    /// Damage to the end record of the image archive is different, because `seeyou-cupx` uses this
    /// record to find the waypoints. The result is then an error, or no warning.
    ///
    /// # Errors
    ///
    /// Returns [`WaypointImportError::Cupx`] if the reader fails, or if the file is not a valid CUPX
    /// file. Returns [`WaypointImportError::Empty`] if the file has no valid waypoints.
    ///
    /// [`File`]: std::fs::File
    pub fn from_cupx(reader: impl Read + Seek) -> Result<Self, WaypointImportError> {
        let (cupx, warnings) = CupxFile::from_reader(reader)?;
        let warnings = warnings.into_iter().filter_map(|warning| {
            let (line, message) = match warning {
                CupxWarning::NoPicturesArchive => return None,
                CupxWarning::CupParseIssue { message, line } => (line, message),
                CupxWarning::InvalidPicturesArchive { message } => {
                    (None, format!("The image archive is damaged: {message}"))
                }
                // The enum is `#[non_exhaustive]`.
                warning => (None, format!("{warning:?}")),
            };
            Some(WaypointWarning { line, message })
        });
        let mut dataset = Self::new(cupx.waypoints().to_vec(), warnings.collect())?;

        let names: HashSet<_> = cupx.picture_names().map(|it| it.to_lowercase()).collect();
        for (waypoint, source) in dataset.waypoints.iter_mut().zip(cupx.waypoints()) {
            let images = source.pictures.iter();
            let images = images.filter(|name| names.contains(&name.to_lowercase()));
            waypoint.images = images.cloned().collect();
        }
        Ok(dataset)
    }

    fn new(
        waypoints: Vec<seeyou_cup::Waypoint>,
        warnings: Vec<WaypointWarning>,
    ) -> Result<Self, WaypointImportError> {
        if waypoints.is_empty() {
            return Err(WaypointImportError::Empty);
        }
        Ok(Self {
            waypoints: waypoints.into_iter().map(Waypoint::from).collect(),
            warnings,
        })
    }

    pub fn waypoints(&self) -> &[Waypoint] {
        &self.waypoints
    }

    pub fn warnings(&self) -> &[WaypointWarning] {
        &self.warnings
    }

    /// Sets [`Waypoint::terrain_elevation`] of each waypoint from the current terrain data.
    ///
    /// `terrain` returns the terrain elevation at a position, or `None` without terrain data. This
    /// calls it only for waypoints whose elevation [may be unknown](may_be_unknown).
    ///
    /// Returns whether a waypoint changed. Only then, this copies a dataset that has other owners.
    pub fn update_terrain(
        self: &mut Arc<Self>,
        mut terrain: impl FnMut(LatLon) -> Option<MslAltitude>,
    ) -> bool {
        let mut changes = Vec::new();
        for (index, waypoint) in self.waypoints.iter().enumerate() {
            if !may_be_unknown(waypoint.elevation) {
                continue;
            }
            let elevation = terrain(waypoint.position)
                .and_then(|terrain| terrain_replacement(waypoint.elevation, terrain));
            if elevation != waypoint.terrain_elevation {
                changes.push((index, elevation));
            }
        }
        if changes.is_empty() {
            return false;
        }
        let dataset = Arc::make_mut(self);
        for (index, elevation) in changes {
            dataset.waypoints[index].terrain_elevation = elevation;
        }
        true
    }
}

impl From<seeyou_cup::Waypoint> for Waypoint {
    fn from(point: seeyou_cup::Waypoint) -> Self {
        let runway_length = point
            .runway_length
            .map(|value| Length::from_meters(value.to_meters()));

        // Some CUP files contain the direction 0 without a length for an unknown runway.
        let has_length = runway_length.is_some_and(|length| length > Length::ZERO);
        let runway_direction = point
            .runway_direction
            .filter(|&direction| direction != 0 || has_length);

        Self {
            name: point.name,
            frequency: point.frequency,
            notes: point.description,
            position: LatLon::from_degrees(point.latitude, point.longitude),
            kind: point.style,
            elevation: point
                .elevation
                .map(|value| MslAltitude::new(Length::from_meters(value.to_meters()))),
            terrain_elevation: None,
            runway_direction,
            runway_length,
            runway_width: point
                .runway_width
                .map(|value| Length::from_meters(value.to_meters())),
            images: Vec::new(),
        }
    }
}

/// Reads one image from a CUPX file.
///
/// `name` is a name from [`Waypoint::images`]. This returns the original bytes, which are not always
/// a valid image.
///
/// # Errors
///
/// Returns an error if the reader fails, if the file is not a valid CUPX file, if it does not contain
/// the image, or if the compressed data of the image is damaged.
pub fn read_cupx_image(
    reader: impl Read + Seek,
    name: &str,
) -> Result<Vec<u8>, seeyou_cupx::Error> {
    let (mut cupx, _) = CupxFile::from_reader(reader)?;
    let mut bytes = Vec::new();
    cupx.read_picture(name)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Returns whether an elevation from a waypoint file can mean that the elevation is unknown.
///
/// This is a missing elevation, or an elevation of exactly 0 m. The 0 m can also be correct, for
/// example at an airfield near the sea. Only the terrain can tell the difference, see
/// [`terrain_replacement()`].
pub fn may_be_unknown(elevation: Option<MslAltitude>) -> bool {
    elevation.is_none_or(|elevation| elevation == MslAltitude::ZERO)
}

/// Returns the terrain elevation at a waypoint if it replaces the elevation from the file.
///
/// The terrain always replaces a missing elevation.
///
/// Some files contain 0 m for an unknown elevation. The arrival height would then be too high. The
/// terrain replaces 0 m if it is more than 20 m high. At a real airfield near the sea, the terrain
/// data is seldom that far off.
pub fn terrain_replacement(
    elevation: Option<MslAltitude>,
    terrain: MslAltitude,
) -> Option<MslAltitude> {
    let is_high = terrain.into_inner() > Length::from_meters(20.);
    (elevation.is_none() || (may_be_unknown(elevation) && is_high)).then_some(terrain)
}
