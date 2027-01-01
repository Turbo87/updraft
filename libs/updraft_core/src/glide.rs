use crate::navigation_cache::NavigationCache;
use crate::{
    ArrivalReserve, DerivedAltitudeInstruments, MacCready, WaypointSnapshot, WaypointSource,
    topic::Instruments,
};
use serde::Serialize;
use updraft_geo::{BoundingBox, LatLon};
use updraft_polar::{GlidePolar, GlideSolution};
use updraft_units::{Angle, Length, Speed};
use updraft_waypoint::{Waypoint, WaypointKind};

/// Waypoints and glide inputs captured by one core query.
/// Later sensor, catalog, and settings changes do not alter this snapshot.
#[derive(Clone, Debug)]
pub struct GlideSnapshot {
    pub waypoints: WaypointSnapshot,
    pub instruments: Instruments,
    /// The polar with the current water and bugs, or `None` when the aircraft has no polar.
    pub polar: Option<GlidePolar>,
    pub mac_cready: MacCready,
    pub arrival_reserve: ArrivalReserve,
}

/// Arrival height above field elevation and reserve, without terrain clearance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaypointArrival {
    pub margin: Length,
    pub status: ArrivalStatus,
    pub stale: bool,
}

/// Tells whether an arrival keeps the arrival reserve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum ArrivalStatus {
    /// The arrival height is at or above the reserve.
    Reachable,
    /// The arrival height is below the reserve, but above the destination elevation.
    BelowReserve,
    /// The arrival height is at or below the destination elevation.
    Unreachable,
}

/// Results for selected landables, identified within one catalog generation.
#[derive(Clone, Debug, PartialEq)]
pub struct WaypointArrivals {
    pub generation: u64,
    pub entries: Vec<WaypointArrivalEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaypointArrivalEntry {
    pub source_index: usize,
    pub waypoint_index: usize,
    pub arrival: Option<WaypointArrival>,
}

/// The glide values from the ownship to a selected position.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PositionGlide {
    /// The arrival, or `None` when the glide has no solution.
    pub arrival: Option<GlideArrival>,
    /// The distance divided by the height above the position elevation and the reserve.
    /// `None` when that height is zero or less, because then no glide ratio reaches the position.
    pub required_glide_ratio: Option<f64>,
    /// Tells whether the GPS position or the fused altitude is stale.
    pub stale: bool,
}

/// The arrival at a selected position.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GlideArrival {
    /// The arrival height above the position elevation and the reserve, in meters.
    pub margin_meters: f64,
    pub status: ArrivalStatus,
}

impl GlideSnapshot {
    /// Calculates all landables within the viewport plus 10% on each side.
    /// Padding uses latitude and longitude spans. The viewport must follow `BoundingBox`'s contract.
    /// Indices include disabled and unavailable sources, and non-landable waypoints.
    /// Selected waypoints without a solution remain in the batch with `arrival: None`.
    pub fn arrivals_in(&self, viewport: BoundingBox) -> WaypointArrivals {
        let bounds = buffered_viewport(viewport);
        let mut entries = Vec::new();
        for (source_index, source) in self.waypoints.catalog.sources.values().enumerate() {
            let WaypointSource::Active(dataset) = source else {
                continue;
            };
            for (waypoint_index, waypoint) in dataset.waypoints().iter().enumerate() {
                let landable = matches!(
                    waypoint.kind,
                    WaypointKind::GrassAirfield
                        | WaypointKind::SolidAirfield
                        | WaypointKind::GlidingAirfield
                        | WaypointKind::Outlanding
                );
                if landable && bounds.contains(waypoint.position) {
                    entries.push(WaypointArrivalEntry {
                        source_index,
                        waypoint_index,
                        arrival: self.arrival_at(waypoint),
                    });
                }
            }
        }
        WaypointArrivals {
            generation: self.waypoints.generation,
            entries,
        }
    }

    /// Calculates a direct arrival using fused altitude and the available wind, or calm air.
    /// Stale position or altitude marks the result stale. Stale wind remains usable.
    /// Returns `None` for a missing position, fused altitude, or polar, for a waypoint without an
    /// elevation, or for an unsolvable glide.
    pub fn arrival_at(&self, waypoint: &Waypoint) -> Option<WaypointArrival> {
        let elevation = waypoint.effective_elevation()?.into_inner();
        self.arrival_at_position(waypoint.position, elevation)
    }

    /// Calculates the arrival and the required glide ratio to a position with a known elevation.
    /// Returns `None` for a missing position or fused altitude.
    pub fn glide_at_position(
        &self,
        destination: LatLon,
        elevation: Length,
    ) -> Option<PositionGlide> {
        let (position, altitude) = self.ownship()?;
        let height =
            altitude.altitude_msl_meters - elevation.as_meters() - self.arrival_reserve.meters();
        let distance = position.distance(destination);
        let arrival = self.arrival_at_position(destination, elevation);
        Some(PositionGlide {
            arrival: arrival.map(|arrival| GlideArrival {
                margin_meters: arrival.margin.as_meters(),
                status: arrival.status,
            }),
            required_glide_ratio: (height > 0.).then(|| distance.as_meters() / height),
            stale: self.instruments.gps.is_some_and(|gps| gps.stale) || altitude.stale,
        })
    }

    /// Returns the glide ratio to a position: the distance over the ground divided by the height loss.
    /// It uses the same polar, MacCready value, and wind as an arrival.
    /// Returns `None` for a missing position, fused altitude, or polar, or an unsolvable glide.
    pub fn glide_ratio_to(&self, destination: LatLon) -> Option<f64> {
        let (position, altitude) = self.ownship()?;
        let (_, bearing) = position.distance_bearing(destination);
        // The ratio does not depend on the distance, so this also works at the destination.
        let distance = Length::from_kilometers(1.);
        let glide = self.solve_glide(distance, bearing, altitude, None)?;
        Some(distance.as_meters() / glide.height_loss.as_meters())
    }

    pub fn arrival_at_position(
        &self,
        destination: LatLon,
        elevation: Length,
    ) -> Option<WaypointArrival> {
        let (position, _) = self.ownship()?;
        self.arrival_after([position.distance_bearing(destination)], elevation, None)
    }

    /// Calculates the arrival at the end of a way from the ownship, see [`Self::altitude_after()`].
    ///
    /// Returns `None` in the same cases as [`Self::arrival_at()`].
    pub(crate) fn arrival_after(
        &self,
        legs: impl IntoIterator<Item = (Length, Angle)>,
        elevation: Length,
        cache: Option<&NavigationCache>,
    ) -> Option<WaypointArrival> {
        let (altitude, stale) = self.altitude_after(legs, cache)?;
        let reserve = self.arrival_reserve.meters();
        let margin = altitude.as_meters() - elevation.as_meters() - reserve;
        let status = if margin >= 0. {
            ArrivalStatus::Reachable
        } else if margin + reserve > 0. {
            ArrivalStatus::BelowReserve
        } else {
            ArrivalStatus::Unreachable
        };
        Some(WaypointArrival {
            margin: Length::from_meters(margin),
            status,
            stale,
        })
    }

    /// Calculates the altitude above MSL at the end of a way from the ownship, and whether the position or
    /// the present altitude is stale. Each leg of the way has a distance and an initial bearing, which gives its
    /// own head wind and crosswind.
    ///
    /// All legs use the air density at the present altitude, as a direct glide does. The division of a
    /// way into legs with the same bearing thus does not change the result.
    ///
    /// Returns `None` for a missing position, fused altitude, or polar, or an unsolvable glide. The optional
    /// cache keeps the glide solutions for the next calculation to the same target.
    pub(crate) fn altitude_after(
        &self,
        legs: impl IntoIterator<Item = (Length, Angle)>,
        cache: Option<&NavigationCache>,
    ) -> Option<(Length, bool)> {
        let gps = self.instruments.gps?;
        let (_, altitude) = self.ownship()?;
        let mut height_loss = Length::ZERO;
        for (index, (distance, bearing)) in legs.into_iter().enumerate() {
            let cache = cache.map(|cache| (cache, index));
            let glide = self.solve_glide(distance, bearing, altitude, cache)?;
            height_loss += glide.height_loss;
        }
        let altitude_after = Length::from_meters(altitude.altitude_msl_meters) - height_loss;
        Some((altitude_after, gps.stale || altitude.stale))
    }

    /// Returns the glide on one leg. The optional cache comes with the index of the leg.
    fn solve_glide(
        &self,
        distance: Length,
        bearing: Angle,
        altitude: DerivedAltitudeInstruments,
        cache: Option<(&NavigationCache, usize)>,
    ) -> Option<GlideSolution> {
        let derived = self.instruments.derived.as_ref()?;
        let (tailwind, crosswind) = derived.wind.map_or((0., 0.), |wind| {
            let angle = wind.direction_degrees.to_radians() - bearing.as_radians();
            let speed = wind.speed_meters_per_second;
            (-speed * angle.cos(), speed * angle.sin())
        });
        let polar = self.polar?;
        let altitude = Length::from_meters(altitude.altitude_msl_meters);
        let mac_cready = Speed::from_meters_per_second(self.mac_cready.meters_per_second());
        let tailwind = Speed::from_meters_per_second(tailwind);
        let crosswind = Speed::from_meters_per_second(crosswind);
        match cache {
            Some((cache, leg)) => {
                let query = (polar, distance, altitude, mac_cready, tailwind, crosswind);
                cache.solve_glide(leg, query)
            }
            None => polar.solve_glide(distance, altitude, mac_cready, tailwind, crosswind),
        }
    }

    fn ownship(&self) -> Option<(LatLon, DerivedAltitudeInstruments)> {
        let gps = self.instruments.gps?;
        let altitude = self.instruments.derived.as_ref()?.altitude?;
        Some((gps.position.into(), altitude))
    }
}

fn buffered_viewport(viewport: BoundingBox) -> BoundingBox {
    let latitude_margin = viewport.latitude_span().as_degrees() * 0.1;
    let south = (viewport.south().as_degrees() - latitude_margin).max(-90.);
    let north = (viewport.north().as_degrees() + latitude_margin).min(90.);
    let longitude_span = viewport.longitude_span();
    let (west, east) = if longitude_span.as_degrees() * 1.2 >= 360. {
        (Angle::from_degrees(-180.), Angle::from_degrees(180.))
    } else {
        let margin = longitude_span * 0.1;
        (
            (viewport.west() - margin).normalized_signed(),
            (viewport.east() + margin).normalized_signed(),
        )
    };
    BoundingBox::new(
        Angle::from_degrees(south),
        Angle::from_degrees(north),
        west,
        east,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topic::{DerivedAltitudeInstruments, DerivedInstruments, DerivedWindInstruments};
    use crate::{Core, Fix, GetGlideSnapshot, InternalGps, SettingsSnapshot, Timestamp};
    use approx::assert_abs_diff_eq;
    use claims::{assert_gt, assert_lt, assert_none, assert_ok, assert_some, assert_some_eq};
    use updraft_units::MslAltitude;
    use updraft_waypoint::WaypointDataset;

    fn snapshot() -> GlideSnapshot {
        let mut core = Core::new(SettingsSnapshot::default());
        let at = Timestamp::from_millis(0);
        let fix = Fix {
            position: LatLon::from_degrees(0., 0.),
            altitude_ellipsoid: None,
            track: None,
            ground_speed: None,
            fix_time: None,
        };
        core.apply(InternalGps::new(fix), at);
        let mut snapshot = core.apply(GetGlideSnapshot, at).response;
        snapshot.instruments.derived = Some(Box::new(DerivedInstruments {
            altitude: Some(DerivedAltitudeInstruments {
                altitude_msl_meters: 1000.,
                stale: false,
            }),
            wind: None,
            raw_vertical_speed: None,
            vertical_speed: None,
            average_vario: None,
            vario: None,
            airspeed: None,
            heading: None,
            bank: None,
            netto: None,
            relative_vario: None,
            estimated_netto: None,
            estimated_relative_vario: None,
        }));
        snapshot.mac_cready = assert_ok!(MacCready::try_from(0.));
        snapshot
    }

    fn waypoint() -> Waypoint {
        let cup = b"name,code,country,lat,lon,elev,style\nField,,,0000.000N,00006.000E,100m,2\n";
        let dataset = assert_ok!(WaypointDataset::from_cup(cup));
        dataset.waypoints()[0].clone()
    }

    #[test]
    fn arrival_subtracts_glide_loss_field_elevation_and_reserve() {
        let mut snapshot = snapshot();
        let mut waypoint = waypoint();
        let distance = LatLon::from_degrees(0., 0.).distance(waypoint.position);
        let loss = distance.as_meters() / assert_some!(snapshot.polar).best_glide_ratio();
        let arrival = assert_some!(snapshot.arrival_at(&waypoint));
        assert_abs_diff_eq!(
            arrival.margin.as_meters(),
            1000. - loss - 100. - 200.,
            epsilon = 0.001
        );
        assert!(!arrival.stale);
        waypoint.elevation = Some(MslAltitude::new(Length::from_meters(2000.)));
        let below = assert_some!(snapshot.arrival_at(&waypoint));
        assert_eq!(below.margin, arrival.margin - Length::from_meters(1900.));
        waypoint.elevation = Some(MslAltitude::ZERO);
        waypoint.terrain_elevation = Some(MslAltitude::new(Length::from_meters(2000.)));
        assert_some_eq!(snapshot.arrival_at(&waypoint), below);
        waypoint.elevation = None;
        assert_some_eq!(snapshot.arrival_at(&waypoint), below);
        let unknown = Waypoint {
            terrain_elevation: None,
            ..waypoint.clone()
        };
        assert_none!(snapshot.arrival_at(&unknown));
        snapshot.arrival_reserve = assert_ok!(ArrivalReserve::try_from(250.));
        let reserved = assert_some!(snapshot.arrival_at(&waypoint));
        assert_eq!(reserved.margin, below.margin - Length::from_meters(50.));
    }

    #[test]
    fn wind_projection_uses_target_bearing_and_selected_mc() {
        let mut snapshot = snapshot();
        snapshot.mac_cready = assert_ok!(MacCready::try_from(2.));
        let waypoint = waypoint();
        let distance = LatLon::from_degrees(0., 0.).distance(waypoint.position);
        for (direction, tailwind, crosswind) in [(90., -10., 0.), (270., 10., 0.), (0., 0., 10.)] {
            let derived = assert_some!(snapshot.instruments.derived.as_mut());
            derived.wind = Some(DerivedWindInstruments {
                direction_degrees: direction,
                speed_meters_per_second: 10.,
                stale: true,
            });
            let expected = assert_some!(snapshot.polar).solve_glide(
                distance,
                Length::from_meters(1000.),
                Speed::from_meters_per_second(2.),
                Speed::from_meters_per_second(tailwind),
                Speed::from_meters_per_second(crosswind),
            );
            let expected = assert_some!(expected);
            let arrival = assert_some!(snapshot.arrival_at(&waypoint));
            assert_abs_diff_eq!(
                arrival.margin.as_meters(),
                700. - expected.height_loss.as_meters(),
                epsilon = 1e-9
            );
            assert!(!arrival.stale);
        }
    }

    #[test]
    fn each_leg_of_a_way_has_its_own_wind_components() {
        let mut snapshot = snapshot();
        snapshot.mac_cready = assert_ok!(MacCready::try_from(1.));
        let wind = |speed_meters_per_second| DerivedWindInstruments {
            direction_degrees: 90.,
            speed_meters_per_second,
            stale: false,
        };
        assert_some!(snapshot.instruments.derived.as_mut()).wind = Some(wind(10.));
        let leg = |kilometers, bearing| {
            let distance = Length::from_kilometers(kilometers);
            (distance, Angle::from_degrees(bearing))
        };
        let elevation = Length::from_meters(100.);
        let margin = |legs: &[_]| {
            let arrival = snapshot.arrival_after(legs.iter().copied(), elevation, None);
            assert_some!(arrival).margin.as_meters()
        };
        let polar = assert_some!(snapshot.polar);
        let loss = |kilometers, tailwind, crosswind| {
            let [mac_cready, tailwind, crosswind] =
                [1., tailwind, crosswind].map(Speed::from_meters_per_second);
            let distance = Length::from_kilometers(kilometers);
            let altitude = Length::from_meters(1000.);
            let glide = polar.solve_glide(distance, altitude, mac_cready, tailwind, crosswind);
            assert_some!(glide).height_loss.as_meters()
        };
        let losses = loss(10., -10., 0.) + loss(20., 10., 0.) + loss(30., 0., 10.);
        let legs = [leg(10., 90.), leg(20., 270.), leg(30., 0.)];
        assert_abs_diff_eq!(margin(&legs), 700. - losses, epsilon = 1e-9);

        // The division into legs with the same bearing changes nothing.
        let direct = margin(&[leg(100., 90.)]);
        let divided = margin(&[leg(60., 90.), leg(40., 90.)]);
        assert_abs_diff_eq!(divided, direct, epsilon = 1e-9);

        // The wind prevents only the second leg.
        assert_some!(snapshot.instruments.derived.as_mut()).wind = Some(wind(120.));
        let legs = [leg(20., 270.), leg(10., 90.)];
        assert_some!(snapshot.arrival_after([legs[0]], elevation, None));
        assert_none!(snapshot.arrival_after(legs, elevation, None));
    }

    #[test]
    fn glide_ratio_includes_the_wind_and_does_not_depend_on_the_distance() {
        let mut snapshot = snapshot();
        let near = LatLon::from_degrees(0., 0.1);
        let far = LatLon::from_degrees(0., 2.);
        let calm = assert_some!(snapshot.glide_ratio_to(near));
        assert_abs_diff_eq!(
            calm,
            assert_some!(snapshot.polar).best_glide_ratio(),
            epsilon = 0.001
        );
        assert_abs_diff_eq!(
            calm,
            assert_some!(snapshot.glide_ratio_to(far)),
            epsilon = 1e-9
        );
        assert_some!(snapshot.glide_ratio_to(LatLon::from_degrees(0., 0.)));

        let derived = assert_some!(snapshot.instruments.derived.as_mut());
        derived.wind = Some(DerivedWindInstruments {
            direction_degrees: 90.,
            speed_meters_per_second: 10.,
            stale: false,
        });
        assert_lt!(assert_some!(snapshot.glide_ratio_to(far)), calm);
        let west = LatLon::from_degrees(0., -2.);
        assert_gt!(assert_some!(snapshot.glide_ratio_to(west)), calm);
    }

    #[test]
    fn stale_position_or_altitude_retains_the_margin() {
        let mut snapshot = snapshot();
        let waypoint = waypoint();
        let fresh = assert_some!(snapshot.arrival_at(&waypoint));
        for (position_stale, altitude_stale) in [(true, false), (false, true), (true, true)] {
            assert_some!(snapshot.instruments.gps.as_mut()).stale = position_stale;
            let derived = assert_some!(snapshot.instruments.derived.as_mut());
            assert_some!(derived.altitude.as_mut()).stale = altitude_stale;
            let arrival = assert_some!(snapshot.arrival_at(&waypoint));
            assert_eq!(arrival.margin, fresh.margin);
            assert!(arrival.stale);
        }
    }

    #[test]
    fn missing_inputs_and_impossible_wind_have_no_arrival() {
        let waypoint = waypoint();
        let mut missing_position = snapshot();
        missing_position.instruments.gps = None;
        assert_none!(missing_position.arrival_at(&waypoint));
        let mut missing_altitude = snapshot();
        let derived = assert_some!(missing_altitude.instruments.derived.as_mut());
        derived.altitude = None;
        let gps = assert_some!(missing_altitude.instruments.gps.as_mut());
        gps.altitude_meters = Some(1000.);
        assert_none!(missing_altitude.arrival_at(&waypoint));
        let mut missing_fusion = snapshot();
        missing_fusion.instruments.derived = None;
        assert_none!(missing_fusion.arrival_at(&waypoint));
        let mut impossible = snapshot();
        let derived = assert_some!(impossible.instruments.derived.as_mut());
        derived.wind = Some(DerivedWindInstruments {
            direction_degrees: 90.,
            speed_meters_per_second: 120.,
            stale: false,
        });
        assert_none!(impossible.arrival_at(&waypoint));
    }

    #[test]
    fn position_glide_has_the_arrival_and_the_required_glide_ratio() {
        let snapshot = snapshot();
        let position = LatLon::from_degrees(0., 0.1);
        let elevation = Length::from_meters(100.);
        let glide = assert_some!(snapshot.glide_at_position(position, elevation));
        let arrival = assert_some!(snapshot.arrival_at_position(position, elevation));
        let distance = LatLon::from_degrees(0., 0.).distance(position);
        assert_eq!(
            glide,
            PositionGlide {
                arrival: Some(GlideArrival {
                    margin_meters: arrival.margin.as_meters(),
                    status: ArrivalStatus::Reachable,
                }),
                required_glide_ratio: Some(distance.as_meters() / (1000. - 100. - 200.)),
                stale: false,
            }
        );
    }

    #[test]
    fn position_glide_at_or_below_the_reserve_has_no_required_glide_ratio() {
        let snapshot = snapshot();
        let position = LatLon::from_degrees(0., 0.1);
        for elevation in [800., 801., 2000.] {
            let glide = snapshot.glide_at_position(position, Length::from_meters(elevation));
            let glide = assert_some!(glide);
            assert_none!(glide.required_glide_ratio);
            assert_eq!(
                assert_some!(glide.arrival).status,
                ArrivalStatus::Unreachable
            );
        }
        let glide = snapshot.glide_at_position(position, Length::from_meters(799.));
        assert_some!(assert_some!(glide).required_glide_ratio);
    }

    #[test]
    fn position_glide_over_the_ownship_has_a_required_glide_ratio_of_zero() {
        let snapshot = snapshot();
        let position = LatLon::from_degrees(0., 0.);
        let glide = snapshot.glide_at_position(position, Length::from_meters(100.));
        assert_some_eq!(assert_some!(glide).required_glide_ratio, 0.);
    }

    #[test]
    fn position_glide_is_stale_with_a_stale_position_or_altitude() {
        let position = LatLon::from_degrees(0., 0.1);
        let elevation = Length::from_meters(100.);
        for (position_stale, altitude_stale) in [(true, false), (false, true)] {
            let mut snapshot = snapshot();
            assert_some!(snapshot.instruments.gps.as_mut()).stale = position_stale;
            let derived = assert_some!(snapshot.instruments.derived.as_mut());
            assert_some!(derived.altitude.as_mut()).stale = altitude_stale;
            let glide = assert_some!(snapshot.glide_at_position(position, elevation));
            assert!(glide.stale);
        }
    }

    #[test]
    fn position_glide_needs_the_position_and_the_fused_altitude() {
        let position = LatLon::from_degrees(0., 0.1);
        let elevation = Length::from_meters(100.);
        let mut missing_position = snapshot();
        missing_position.instruments.gps = None;
        assert_none!(missing_position.glide_at_position(position, elevation));
        let mut missing_altitude = snapshot();
        let derived = assert_some!(missing_altitude.instruments.derived.as_mut());
        derived.altitude = None;
        assert_none!(missing_altitude.glide_at_position(position, elevation));
    }

    #[test]
    fn position_glide_with_impossible_wind_has_only_the_required_glide_ratio() {
        let mut snapshot = snapshot();
        let derived = assert_some!(snapshot.instruments.derived.as_mut());
        derived.wind = Some(DerivedWindInstruments {
            direction_degrees: 90.,
            speed_meters_per_second: 120.,
            stale: false,
        });
        let position = LatLon::from_degrees(0., 0.1);
        let glide = snapshot.glide_at_position(position, Length::from_meters(100.));
        let glide = assert_some!(glide);
        assert_none!(glide.arrival);
        assert_some!(glide.required_glide_ratio);
    }

    #[test]
    fn position_glide_without_a_polar_has_only_the_required_glide_ratio() {
        let mut snapshot = snapshot();
        snapshot.polar = None;
        let position = LatLon::from_degrees(0., 0.1);
        let glide = snapshot.glide_at_position(position, Length::from_meters(100.));
        let glide = assert_some!(glide);
        assert_none!(glide.arrival);
        assert_some!(glide.required_glide_ratio);
    }

    #[test]
    fn viewport_batch_keeps_catalog_identity_and_only_selects_landables() {
        use crate::{WaypointCatalog, WaypointLoadError};
        use std::{collections::BTreeMap, sync::Arc};

        let mut cup = String::from("name,code,country,lat,lon,elev,style\n");
        for kind in 0..=21 {
            cup.push_str(&format!("Field,,,0000.000N,00006.000E,100m,{kind}\n"));
        }
        cup.push_str("Outside,,,1000.000N,01000.000E,100m,2\n");
        let dataset = Arc::new(assert_ok!(WaypointDataset::from_cup(cup.as_bytes())));
        let mut snapshot = snapshot();
        snapshot.waypoints = WaypointSnapshot {
            generation: 42,
            catalog: Arc::new(WaypointCatalog {
                sources: BTreeMap::from([
                    (
                        "a.cup".into(),
                        WaypointSource::Unavailable(WaypointLoadError::ReadFailed),
                    ),
                    ("aa.cup".into(), WaypointSource::Disabled),
                    ("b.cup".into(), WaypointSource::Active(dataset.clone())),
                    ("c.cup".into(), WaypointSource::Active(dataset.clone())),
                ]),
            }),
        };
        let viewport = bounds(-1., 1., -1., 1.);
        let batch = snapshot.arrivals_in(viewport);
        assert_eq!(batch.generation, 42);
        let identities: Vec<_> = batch
            .entries
            .iter()
            .map(|entry| (entry.source_index, entry.waypoint_index))
            .collect();
        let expected_ids = [
            (2, 2),
            (2, 3),
            (2, 4),
            (2, 5),
            (3, 2),
            (3, 3),
            (3, 4),
            (3, 5),
        ];
        assert_eq!(identities, expected_ids);
        let expected = assert_some!(snapshot.arrival_at(&dataset.waypoints()[2]));
        for entry in batch.entries {
            assert_eq!(assert_some!(entry.arrival), expected);
        }
        snapshot.instruments.gps = None;
        let unavailable = snapshot.arrivals_in(viewport);
        assert_eq!(unavailable.entries.len(), 8);
        for entry in unavailable.entries {
            assert_none!(entry.arrival);
        }
        let empty = snapshot.arrivals_in(bounds(20., 21., 20., 21.));
        assert_eq!(empty.entries.len(), 0);
    }

    fn bounds(south: f64, north: f64, west: f64, east: f64) -> BoundingBox {
        BoundingBox::new(
            Angle::from_degrees(south),
            Angle::from_degrees(north),
            Angle::from_degrees(west),
            Angle::from_degrees(east),
        )
    }

    #[test]
    fn viewport_buffer_expands_each_side_and_handles_global_edges() {
        for (viewport, expected) in [
            (bounds(0., 10., 0., 10.), bounds(-1., 11., -1., 11.)),
            (
                bounds(-10., 10., 170., -170.),
                bounds(-12., 12., 168., -168.),
            ),
            (
                bounds(-89., 89., -170., 170.),
                bounds(-90., 90., -180., 180.),
            ),
            (bounds(1., 1., 2., 2.), bounds(1., 1., 2., 2.)),
        ] {
            let buffered = buffered_viewport(viewport);
            for (actual, expected) in [
                (buffered.south(), expected.south()),
                (buffered.north(), expected.north()),
                (buffered.west(), expected.west()),
                (buffered.east(), expected.east()),
            ] {
                assert_abs_diff_eq!(actual.as_degrees(), expected.as_degrees(), epsilon = 1e-12);
            }
        }
        let mut snapshot = snapshot();
        let waypoint = waypoint();
        use std::{collections::BTreeMap, sync::Arc};
        let cup = b"name,code,country,lat,lon,elev,style\nField,,,0000.000N,00006.000E,100m,2\n";
        let dataset = Arc::new(assert_ok!(WaypointDataset::from_cup(cup)));
        snapshot.waypoints.catalog = Arc::new(crate::WaypointCatalog {
            sources: BTreeMap::from([("field.cup".into(), WaypointSource::Active(dataset))]),
        });
        let viewport = bounds(-1., 1., -1., 0.);
        assert!(!viewport.contains(waypoint.position));
        assert_eq!(snapshot.arrivals_in(viewport).entries.len(), 1);
        let outside_buffer = snapshot.arrivals_in(bounds(-1., 1., -1., -0.01));
        assert_eq!(outside_buffer.entries.len(), 0);
    }
}
