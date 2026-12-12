use crate::macros::{impl_debug_with_unit, impl_quantity_ops};

const LITERS_PER_CUBIC_METER: f64 = 1000.;

/// A volume, stored internally in cubic meters.
///
/// Used for the capacity of water and fuel tanks.
#[derive(Clone, Copy, Default, PartialEq, PartialOrd)]
#[cfg_attr(any(test, feature = "approx"), derive(approx::RelativeEq))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Volume(f64);

impl Volume {
    pub const fn from_liters(liters: f64) -> Self {
        Self(liters / LITERS_PER_CUBIC_METER)
    }

    pub const fn as_liters(self) -> f64 {
        self.0 * LITERS_PER_CUBIC_METER
    }
}

impl_quantity_ops!(Volume);
impl_debug_with_unit!(Volume, " m³");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        assert_eq!(Volume::from_liters(190.).as_liters(), 190.);
    }

    #[test]
    fn debug() {
        assert_eq!(format!("{:?}", Volume::from_liters(190.)), "0.19 m³");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde() {
        use claims::{assert_ok, assert_ok_eq};

        let volume = Volume::from_liters(190.);
        let json = assert_ok!(serde_json::to_string(&volume));
        assert_eq!(json, "0.19");
        assert_ok_eq!(serde_json::from_str::<Volume>(&json), volume);
    }
}
