use updraft_units::Speed;

mod ema;
mod energy;
mod smoothed;
mod velocity;
mod window;

pub use ema::ClimbEma;
pub use energy::EnergyClimb;
pub use smoothed::SmoothedClimbWindow;
pub use velocity::Velocity;
pub use window::ClimbWindow;

/// Averaged climb estimates in metres per second.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ClimbEstimates {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub average_20s: Speed,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub average_30s: Speed,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub normalized_ema: Speed,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub smoothed_20s: Speed,
}

impl ClimbEstimates {
    /// Uses one reported climb for each estimate, until there are enough samples.
    pub fn from_reported(climb: Speed) -> Self {
        Self {
            average_20s: climb,
            average_30s: climb,
            normalized_ema: climb,
            smoothed_20s: climb,
        }
    }
}
