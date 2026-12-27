use crate::{RadioId, UtcInstant};
use updraft_geo::LatLon;
use updraft_units::{Angle, MslAltitude, Speed};

/// One position of an aircraft from WeGlide Live.
///
/// The type has its name from the Open Glider Network (OGN), which is only one of the sources of
/// WeGlide Live.
#[derive(Clone, Debug, PartialEq)]
pub struct OgnReport {
    pub radio_id: RadioId,
    pub name: Option<String>,
    /// The time of the position on the clock of the server.
    pub utc: UtcInstant,
    pub position: LatLon,
    pub altitude_msl: MslAltitude,
    pub track: Angle,
    /// The current climb, which is not an average.
    pub climb: Speed,
}
