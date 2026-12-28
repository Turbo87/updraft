//! The observation zones of task points.

use super::rules::RuleSet;
use serde::{Deserialize, Deserializer, Serialize};

/// The area at a task point that the glider must reach or cross.
///
/// The fields are those of an `ObsZone` line in a [SeeYou CUP file]. A cylinder and a keyhole are
/// zones with certain values. The zone has a center line through the point and consists of two parts:
/// the outer sector between R2 and R1, and the inner sector inside R2. The angle of each part goes from
/// the center line to each side, so 180° is a full circle.
///
/// Deserialization fails when a field is missing or outside of its limits.
///
/// The zones have no effect on the [`TaskProgress`](crate::TaskProgress) yet. A point counts within
/// 500 m.
///
/// [SeeYou CUP file]: https://github.com/naviter/seeyou_file_formats/blob/main/CUP_file_format.md
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Zone {
    style: ZoneStyle,
    /// The outer radius, or half the length of a line. `None` is a sector without an outer limit,
    /// which a CUP file cannot have.
    r1_meters: Option<f64>,
    /// Half the angle of the outer sector.
    a1_degrees: f64,
    /// The radius of the inner sector, or 0 without one.
    r2_meters: f64,
    /// Half the angle of the inner sector. With 0, the area inside R2 does not belong to the zone.
    a2_degrees: f64,
    /// The true direction of the center line for [`ZoneStyle::Fixed`]. All other styles ignore it.
    ///
    /// It points from the zone to the point, so the zone is on the opposite side of the point.
    a12_degrees: f64,
    /// Whether the zone is a line through the point, at a right angle to the center line. A line
    /// ignores A1, R2, and A2. Only the start and the finish can have one.
    line: bool,
}

/// Tells where the center line of a [`Zone`] points. The zone is on the opposite side of the point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum ZoneStyle {
    /// The direction is [`Zone::a12_degrees`].
    Fixed,
    /// To the middle between the directions to the previous and the next point. The start and the finish
    /// have only one of these points, and the center line points to it.
    Symmetrical,
    ToNextPoint,
    ToPreviousPoint,
    ToStartPoint,
}

impl Zone {
    /// Checks the limits of all values.
    ///
    /// # Errors
    ///
    /// Returns an error when a value is outside of its limits, when R2 is not smaller than R1, or when
    /// a line or a full circle has no outer limit. A line ignores A1 and R2, so they can have each
    /// value within their own limits.
    fn validate(&self) -> Result<(), &'static str> {
        let is_radius_valid = match self.r1_meters {
            Some(r1) if self.line => (50. ..=50_000.).contains(&r1),
            Some(r1) => (100. ..=200_000.).contains(&r1) && self.r2_meters < r1,
            None => !self.line && self.a1_degrees < 180.,
        };
        if !is_radius_valid || !(0. ..=50_000.).contains(&self.r2_meters) {
            return Err("Invalid radius of a zone");
        }
        if !(0.5..=180.).contains(&self.a1_degrees)
            || !(0. ..=180.).contains(&self.a2_degrees)
            || !(0. ..360.).contains(&self.a12_degrees)
        {
            return Err("Invalid angle of a zone");
        }
        Ok(())
    }

    pub(super) fn is_line(&self) -> bool {
        self.line
    }

    /// The turnpoint zone of the German contest rules: a sector of 90° with a radius of 10 km,
    /// together with a cylinder of 500 m.
    pub(super) const DAEC_KEYHOLE: Self = Self {
        style: ZoneStyle::Symmetrical,
        r1_meters: Some(10_000.),
        a1_degrees: 45.,
        r2_meters: 500.,
        a2_degrees: 180.,
        a12_degrees: 0.,
        line: false,
    };

    /// The turnpoint zone of the DMSt and FAI rules: a sector of 90° without an outer limit, together
    /// with a cylinder of 500 m.
    ///
    /// The rules define the sector and the cylinder as alternatives, and each of them is sufficient.
    pub(super) const OPEN_KEYHOLE: Self = Self {
        r1_meters: None,
        ..Self::DAEC_KEYHOLE
    };

    pub(super) const fn cylinder(radius_meters: f64) -> Self {
        Self {
            style: ZoneStyle::Symmetrical,
            r1_meters: Some(radius_meters),
            a1_degrees: 180.,
            r2_meters: 0.,
            a2_degrees: 0.,
            a12_degrees: 0.,
            line: false,
        }
    }

    /// Returns a line at a right angle to the only leg of the start or of the finish.
    pub(super) const fn line(length_meters: f64) -> Self {
        Self {
            line: true,
            ..Self::cylinder(length_meters / 2.)
        }
    }
}

impl<'de> Deserialize<'de> for Zone {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Fields {
            style: ZoneStyle,
            // Without this function, a missing value would be `None`. A damaged file would thus
            // remove the outer limit of a sector.
            #[serde(deserialize_with = "Option::deserialize")]
            r1_meters: Option<f64>,
            a1_degrees: f64,
            r2_meters: f64,
            a2_degrees: f64,
            a12_degrees: f64,
            line: bool,
        }

        let fields = Fields::deserialize(deserializer)?;
        let zone = Self {
            style: fields.style,
            r1_meters: fields.r1_meters,
            a1_degrees: fields.a1_degrees,
            r2_meters: fields.r2_meters,
            a2_degrees: fields.a2_degrees,
            a12_degrees: fields.a12_degrees,
            line: fields.line,
        };
        zone.validate().map_err(serde::de::Error::custom)?;
        Ok(zone)
    }
}

/// The zones that a [`RuleSet`] gives to the points of a task.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuleSetZones {
    pub start: Zone,
    pub turnpoint: Zone,
    pub finish: Zone,
}

impl Default for RuleSetZones {
    fn default() -> Self {
        RuleSet::default().zones()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TaskPoint;
    use claims::{assert_err, assert_none, assert_ok, assert_some_eq};
    use serde_json::{Value, json};

    /// Deserializes a task point with `zone`.
    fn load(zone: &Value) -> serde_json::Result<Option<Zone>> {
        let target = json!({"type": "mapPosition", "latitudeDegrees": 50., "longitudeDegrees": 6.});
        let point = json!({"id": 0, "target": target, "zone": zone});
        serde_json::from_value(point).map(|point: TaskPoint| point.zone)
    }

    /// Returns the JSON of `zone` with other `values`.
    fn with(zone: Zone, values: Value) -> Value {
        let mut json = assert_ok!(serde_json::to_value(zone));
        for (field, value) in values.as_object().unwrap() {
            json[field] = value.clone();
        }
        json
    }

    #[test]
    fn rule_sets_have_valid_zones() {
        use RuleSet::*;
        for rule_set in [Racing, Aat, Dmst, Fai, GrandPrix] {
            let RuleSetZones {
                start,
                turnpoint,
                finish,
            } = rule_set.zones();
            for zone in [start, turnpoint, finish] {
                assert_ok!(zone.validate(), "{rule_set:?} {zone:?}");
            }
        }
    }

    #[test]
    fn valid_zones_do_not_change() {
        let RuleSetZones { start, finish, .. } = RuleSet::Racing.zones();
        let keyhole = Zone::DAEC_KEYHOLE;
        for json in [
            with(start, json!({})),
            with(keyhole, json!({})),
            with(finish, json!({})),
            with(start, json!({"r1Meters": 50.})),
            with(start, json!({"r1Meters": 50_000., "r2Meters": 50_000.})),
            with(finish, json!({"r1Meters": 100.})),
            with(
                finish,
                json!({"r1Meters": 200_000., "r2Meters": 50_000., "a2Degrees": 0.}),
            ),
            with(keyhole, json!({"r1Meters": null, "a1Degrees": 0.5})),
            with(keyhole, json!({"style": "fixed", "a12Degrees": 359.9})),
        ] {
            let zone = assert_ok!(load(&json), "{json}");
            assert_eq!(assert_ok!(serde_json::to_value(zone)), json);
        }
        assert_none!(assert_ok!(load(&Value::Null)));
        assert_some_eq!(assert_ok!(load(&with(keyhole, json!({})))), keyhole);
    }

    #[test]
    fn zones_outside_of_the_limits_are_not_valid() {
        let RuleSetZones { start, finish, .. } = RuleSet::Racing.zones();
        let keyhole = Zone::DAEC_KEYHOLE;
        for json in [
            with(start, json!({"r1Meters": 49.9})),
            with(start, json!({"r1Meters": 50_001.})),
            with(start, json!({"r1Meters": null})),
            with(finish, json!({"r1Meters": 99.9})),
            with(finish, json!({"r1Meters": 200_001.})),
            // A full circle without a limit would be the whole Earth.
            with(finish, json!({"r1Meters": null})),
            with(keyhole, json!({"r2Meters": 10_000.})),
            with(keyhole, json!({"r2Meters": -1.})),
            with(keyhole, json!({"r1Meters": 60_000., "r2Meters": 50_001.})),
            with(keyhole, json!({"a1Degrees": 0.4})),
            with(keyhole, json!({"a1Degrees": 180.1})),
            with(keyhole, json!({"a2Degrees": -1.})),
            with(keyhole, json!({"a2Degrees": 180.1})),
            with(keyhole, json!({"a12Degrees": -1.})),
            with(keyhole, json!({"a12Degrees": 360.})),
            with(keyhole, json!({"style": "unknown"})),
            with(keyhole, json!({"line": 1})),
        ] {
            assert_err!(load(&json), "{json}");
        }
    }

    #[test]
    fn a_zone_needs_all_fields() {
        let json = assert_ok!(serde_json::to_value(Zone::DAEC_KEYHOLE));
        for field in json.as_object().unwrap().keys() {
            let mut json = json.clone();
            json.as_object_mut().unwrap().remove(field);
            assert_err!(load(&json), "{field}");
        }
    }
}
