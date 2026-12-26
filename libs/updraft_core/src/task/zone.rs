//! The observation zones of task points.

use serde::Serialize;

/// The area at a task point that the glider must reach or cross.
///
/// The fields are those of an `ObsZone` line in a [SeeYou CUP file]. A cylinder and a keyhole are
/// zones with certain values. The zone has a center line through the point and consists of two parts:
/// the outer sector between R2 and R1, and the inner sector inside R2. The angle of each part goes from
/// the center line to each side, so 180° is a full circle.
///
/// The zones have no effect on the [`TaskProgress`](crate::TaskProgress) yet. A point counts within
/// 500 m.
///
/// [SeeYou CUP file]: https://github.com/naviter/seeyou_file_formats/blob/main/CUP_file_format.md
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Zone {
    pub style: ZoneStyle,
    /// The outer radius, or half the length of a line. `None` is a sector without an outer limit,
    /// which a CUP file cannot have.
    pub r1_meters: Option<f64>,
    /// Half the angle of the outer sector.
    pub a1_degrees: f64,
    /// The radius of the inner sector, or 0 without one.
    pub r2_meters: f64,
    /// Half the angle of the inner sector. With 0, the area inside R2 does not belong to the zone.
    pub a2_degrees: f64,
    /// The true direction of the center line for [`ZoneStyle::Fixed`]. All other styles ignore it.
    ///
    /// It points from the zone to the point, so the zone is on the opposite side of the point.
    pub a12_degrees: f64,
    /// Whether the zone is a line through the point, at a right angle to the center line. A line
    /// ignores A1, R2, and A2.
    pub line: bool,
}

/// Tells where the center line of a [`Zone`] points. The zone is on the opposite side of the point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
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
    /// The turnpoint zone of the German contest rules: a sector of 90° with a radius of 10 km,
    /// together with a cylinder of 500 m.
    const DAEC_KEYHOLE: Self = Self {
        style: ZoneStyle::Symmetrical,
        r1_meters: Some(10_000.),
        a1_degrees: 45.,
        r2_meters: 500.,
        a2_degrees: 180.,
        a12_degrees: 0.,
        line: false,
    };

    const fn cylinder(radius_meters: f64) -> Self {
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
    const fn line(length_meters: f64) -> Self {
        Self {
            line: true,
            ..Self::cylinder(length_meters / 2.)
        }
    }
}

/// The zones that a rule set gives to the points of a task.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuleSetZones {
    pub start: Zone,
    pub turnpoint: Zone,
    pub finish: Zone,
}

impl RuleSetZones {
    /// The zones of a racing task in the German contest rules ([SWO 2026]).
    ///
    /// The rules permit a shorter start line and a larger finish cylinder. The task sheet of the
    /// contest has the exact values.
    ///
    /// [SWO 2026]: https://www.daec.de/media/files/2026/Segelflug/Regelwerke/SWO2026.pdf
    pub const RACING: Self = Self {
        start: Zone::line(20_000.),
        turnpoint: Zone::DAEC_KEYHOLE,
        finish: Zone::cylinder(5_000.),
    };
}

impl Default for RuleSetZones {
    fn default() -> Self {
        Self::RACING
    }
}
