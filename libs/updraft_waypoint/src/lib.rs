//! Canonical waypoint data imported from CUP sources.

use seeyou_cup::CupFile;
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
    pub elevation: MslAltitude,
    /// The runway direction in degrees, or `None` if it is unknown.
    ///
    /// The directions 0 and 360 both mean north. The direction 0 occurs only with a runway length
    /// above zero.
    pub runway_direction: Option<u16>,
    pub runway_length: Option<Length>,
    pub runway_width: Option<Length>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaypointWarning {
    pub line: Option<u64>,
    pub message: String,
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
    #[error("The file contains no valid waypoints")]
    Empty,
}

impl WaypointDataset {
    /// Imports the waypoints and warnings from a CUP file.
    pub fn from_cup(bytes: &[u8]) -> Result<Self, WaypointImportError> {
        let (cup, warnings) = CupFile::from_reader(bytes)?;
        if cup.waypoints.is_empty() {
            return Err(WaypointImportError::Empty);
        }
        let waypoints = cup.waypoints.into_iter().map(Waypoint::from).collect();
        let warnings = warnings
            .into_iter()
            .map(|warning| WaypointWarning {
                line: warning.line(),
                message: warning.message().to_owned(),
            })
            .collect();
        Ok(Self {
            waypoints,
            warnings,
        })
    }

    pub fn waypoints(&self) -> &[Waypoint] {
        &self.waypoints
    }

    pub fn warnings(&self) -> &[WaypointWarning] {
        &self.warnings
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
            elevation: MslAltitude::new(Length::from_meters(point.elevation.to_meters())),
            runway_direction,
            runway_length,
            runway_width: point
                .runway_width
                .map(|value| Length::from_meters(value.to_meters())),
        }
    }
}
