use crate::navigation_cache::NavigationCache;
use crate::{
    AltitudeInstrument, GlideSnapshot, LatLon, PublishedTrafficTarget, Timestamp, TrafficState,
    TrafficTargetId, WaypointArrival,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use updraft_flarmnet::FlarmnetDatabase;
use updraft_units::{Length, MslAltitude};
use updraft_waypoint::terrain_replacement;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum NavigationTarget {
    Task,
    Traffic {
        #[cfg_attr(feature = "ts", ts(type = "string"))]
        id: TrafficTargetId,
    },
    MapPosition {
        latitude_degrees: f64,
        longitude_degrees: f64,
    },
    Waypoint {
        name: String,
        latitude_degrees: f64,
        longitude_degrees: f64,
        /// The elevation from the waypoint file in meters above MSL, or `None` if the file has no
        /// valid elevation.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        elevation_meters: Option<f64>,
    },
}

impl From<LatLon> for NavigationTarget {
    fn from(position: LatLon) -> Self {
        Self::MapPosition {
            latitude_degrees: position.latitude_degrees,
            longitude_degrees: position.longitude_degrees,
        }
    }
}

impl NavigationTarget {
    pub fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Task, Self::Task) => true,
            (Self::Traffic { id }, Self::Traffic { id: other }) => id == other,
            (
                Self::Waypoint { name, .. },
                Self::Waypoint {
                    name: other_name, ..
                },
            ) => name == other_name && self.is_at_same_place(other),
            (Self::MapPosition { .. }, Self::MapPosition { .. }) => self.is_at_same_place(other),
            _ => false,
        }
    }

    /// Returns whether two targets have the same position, with a tolerance of 0.0001°, which is up to
    /// 11 m. Only waypoints and map positions can be at the same place.
    pub fn is_at_same_place(&self, other: &Self) -> bool {
        let Some((a, b)) = self.position().zip(other.position()) else {
            return false;
        };
        let longitude = (a.longitude_degrees - b.longitude_degrees).abs();
        (a.latitude_degrees - b.latitude_degrees).abs() <= 0.0001
            && longitude.min(360. - longitude) <= 0.0001
    }

    pub fn position(&self) -> Option<LatLon> {
        match *self {
            Self::Traffic { .. } | Self::Task => None,
            Self::MapPosition {
                latitude_degrees,
                longitude_degrees,
            }
            | Self::Waypoint {
                latitude_degrees,
                longitude_degrees,
                ..
            } => Some(LatLon {
                latitude_degrees,
                longitude_degrees,
            }),
        }
    }

    /// Returns whether the arrival height at this target depends on the terrain elevation there.
    ///
    /// This applies to a map position, and to a waypoint whose elevation
    /// [may be unknown](updraft_waypoint::may_be_unknown).
    pub fn uses_terrain(&self) -> bool {
        match *self {
            Self::MapPosition { .. } => true,
            Self::Waypoint {
                elevation_meters, ..
            } => updraft_waypoint::may_be_unknown(elevation_meters.map(msl)),
            Self::Traffic { .. } | Self::Task => false,
        }
    }

    /// Returns the elevation for the arrival height. `terrain_meters` is the terrain elevation at the
    /// target above MSL, or `None` when it is not known.
    pub(crate) fn elevation(&self, terrain_meters: Option<f64>) -> Option<MslAltitude> {
        let terrain = terrain_meters.map(msl);
        match *self {
            Self::MapPosition { .. } => terrain,
            Self::Waypoint {
                elevation_meters, ..
            } => {
                let elevation = elevation_meters.map(msl);
                let replacement = terrain.and_then(|it| terrain_replacement(elevation, it));
                replacement.or(elevation)
            }
            Self::Traffic { .. } | Self::Task => None,
        }
    }

    /// Returns the last known name of a traffic target, or `None` for all other targets.
    pub fn traffic_name(
        &self,
        traffic: &TrafficState,
        database: &FlarmnetDatabase,
    ) -> Option<String> {
        let Self::Traffic { id } = *self else {
            return None;
        };
        traffic.last_known_name(id, database)
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        let Some(position) = self.position() else {
            return Ok(());
        };
        let invalid_elevation = matches!(self, Self::Waypoint { elevation_meters: Some(meters), .. } if !meters.is_finite());
        if !(-90. ..=90.).contains(&position.latitude_degrees)
            || !(-180. ..=180.).contains(&position.longitude_degrees)
            || invalid_elevation
        {
            return Err("Invalid navigation target");
        }
        Ok(())
    }
}

fn msl(meters: f64) -> MslAltitude {
    MslAltitude::new(Length::from_meters(meters))
}

/// A target that the pilot recently selected for the navigation or unpinned.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RecentTarget {
    pub target: NavigationTarget,
    /// The competition ID of a traffic target, else its registration.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub traffic_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Navigation {
    pub target: NavigationTarget,
    pub position: Option<LatLon>,
    pub guidance: Option<NavigationGuidance>,
    pub arrival: Option<NavigationArrival>,
    pub traffic: Option<NavigationTraffic>,
    /// The competition ID of a traffic target, else its registration.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub traffic_name: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NavigationGuidance {
    pub distance_meters: f64,
    pub bearing_degrees: f64,
    pub relative_bearing_degrees: Option<f64>,
    pub stale: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NavigationArrival {
    pub margin_meters: f64,
    pub stale: bool,
}

impl From<WaypointArrival> for NavigationArrival {
    fn from(arrival: WaypointArrival) -> Self {
        Self {
            margin_meters: arrival.margin.as_meters(),
            stale: arrival.stale,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NavigationTraffic {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub age_seconds: u64,
    pub stale: bool,
    pub relative_altitude: Option<AltitudeInstrument>,
}

impl Navigation {
    /// Names a traffic target without a name in its last report, for example before its first
    /// report.
    pub fn resolve_traffic_name(&mut self, traffic: &TrafficState, database: &FlarmnetDatabase) {
        if self.traffic_name.is_none() {
            self.traffic_name = self.target.traffic_name(traffic, database);
        }
    }

    pub fn new(
        target: NavigationTarget,
        glide: &GlideSnapshot,
        terrain_elevation: Option<f64>,
        report: Option<&(PublishedTrafficTarget, Timestamp)>,
        at: Timestamp,
        cache: &NavigationCache,
    ) -> Self {
        let traffic = report.map(|(report, published_at)| {
            let position_age = Duration::from_secs(report.position_age_seconds);
            let age = position_age + at.saturating_since(*published_at);
            let stale = report.stale || age >= crate::traffic::OLD_AFTER;
            let relative_altitude = glide
                .instruments
                .derived
                .as_ref()
                .and_then(|derived| derived.altitude)
                .zip(report.altitude_msl_meters)
                .map(|(ownship, target)| AltitudeInstrument {
                    meters: target - ownship.altitude_msl_meters,
                    stale: stale || ownship.stale,
                });
            NavigationTraffic {
                age_seconds: age.as_secs(),
                stale,
                relative_altitude,
            }
        });
        let position = target
            .position()
            .or_else(|| report.map(|(report, _)| report.position));
        let course = glide.instruments.gps.zip(position).map(|(gps, position)| {
            let (distance, bearing) = cache.distance_bearing(gps.position.into(), position.into());
            (gps, distance, bearing)
        });
        let guidance = course.map(|(gps, distance, bearing)| {
            let bearing_degrees = bearing.as_degrees().rem_euclid(360.);
            NavigationGuidance {
                distance_meters: distance.as_meters(),
                bearing_degrees,
                relative_bearing_degrees: gps
                    .track_degrees
                    .map(|track| (bearing_degrees - track + 180.).rem_euclid(360.) - 180.),
                stale: gps.stale || traffic.as_ref().is_some_and(|traffic| traffic.stale),
            }
        });
        let arrival = target.elevation(terrain_elevation).zip(course);
        let arrival = arrival.and_then(|(elevation, (_, distance, bearing))| {
            let elevation = elevation.into_inner();
            let arrival = glide.arrival_after([(distance, bearing)], elevation, Some(cache))?;
            Some(arrival.into())
        });
        Self {
            traffic_name: report.and_then(|(report, _)| report.identity.name().map(Into::into)),
            traffic,
            arrival,
            target,
            position,
            guidance,
        }
    }
}
