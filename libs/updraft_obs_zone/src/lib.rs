//! Detects how a track enters, leaves, or crosses an observation zone, on the WGS84 ellipsoid.
//!
//! [`SectorZone`] describes a cylinder, a keyhole, or another sector, and [`LineZone`] a line. The
//! crate has no knowledge of tasks, so the caller gives the direction of each zone.
//!
//! The limits of a zone are exact. The track between two positions is a straight line on a flat map
//! around the center of the zone. For two positions 10 km apart, it differs from the geodesic by up to
//! 0.1 m within 500 km of the center. For 100 km, it differs by up to about 10 m.

mod flat_map;
mod line_zone;
mod sector_zone;

pub use line_zone::LineZone;
pub use sector_zone::{SectorZone, ZoneVisit};
