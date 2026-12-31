use crate::{LatLon, NavigationTarget};
use serde::{Deserialize, Serialize};

/// The target of an AAT area that the pilot moved.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ManualTarget {
    /// The ID of the task point with the area.
    pub id: u32,
    pub position: LatLon,
}

impl ManualTarget {
    /// Checks the position.
    ///
    /// # Errors
    ///
    /// Returns an error when the latitude or the longitude is not a number or out of range.
    pub fn validate(&self) -> Result<(), &'static str> {
        NavigationTarget::from(self.position).validate()
    }
}
