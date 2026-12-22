//! Converts the fixes of the internal GPS receiver for the core.

use tauri_plugin_updraft::Fix as ReportedFix;
use updraft_core::{Fix as CoreFix, UtcInstant};
use updraft_geo::LatLon;
use updraft_units::{Angle, EllipsoidAltitude, Length, Speed};

/// Converts a fix that the platform reported.
pub fn core_fix(reported: ReportedFix) -> CoreFix {
    CoreFix {
        position: LatLon::from_degrees(reported.latitude_degrees, reported.longitude_degrees),
        altitude_ellipsoid: reported
            .altitude_ellipsoid_meters
            .map(Length::from_meters)
            .map(EllipsoidAltitude::new),
        track: reported.track_degrees.map(Angle::from_degrees),
        ground_speed: reported
            .ground_speed_meters_per_second
            .map(Speed::from_meters_per_second),
        fix_time: Some(UtcInstant::from_unix_milliseconds(
            reported.unix_time_milliseconds,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_some_eq;

    #[test]
    fn reported_epoch_time_becomes_core_fix_time() {
        let converted = core_fix(ReportedFix {
            latitude_degrees: 50.823,
            longitude_degrees: 6.186,
            altitude_ellipsoid_meters: None,
            track_degrees: None,
            ground_speed_meters_per_second: None,
            unix_time_milliseconds: 1_767_268_800_000,
            horizontal_accuracy_meters: None,
            used_satellites: None,
            mock: None,
            elapsed_realtime_nanos: None,
            received_at_nanos: 1_000_000_000,
        });

        assert_some_eq!(
            converted.fix_time,
            UtcInstant::from_unix_milliseconds(1_767_268_800_000)
        );
    }
}
