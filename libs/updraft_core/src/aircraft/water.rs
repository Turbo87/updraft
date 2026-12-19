use crate::{WaterTank, WaterTanks};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

/// The water in the tanks of the active configuration, in liters.
///
/// The name of a tank identifies it. Uppercase and lowercase letters make no
/// difference. A tank without an entry is empty.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Water(BTreeMap<String, f64>);

impl<'de> Deserialize<'de> for Water {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let water = BTreeMap::<String, WaterAmount>::deserialize(deserializer)?;
        let mut tanks = Self::default();
        for (name, amount) in water {
            tanks.set(&name, amount);
        }
        Ok(tanks)
    }
}

impl Water {
    /// Returns the liters in all tanks together.
    pub fn total(&self) -> f64 {
        self.0.values().sum()
    }

    /// Returns the liters in a tank.
    pub fn in_tank(&self, tank: &WaterTank) -> f64 {
        self.0.get(&tank.key()).copied().unwrap_or_default()
    }

    /// Replaces the water in the tank with this name.
    pub fn set(&mut self, name: &str, amount: WaterAmount) {
        self.insert(WaterTank::key_of(name), amount.0);
    }

    /// Returns the water that fits into `tanks`.
    ///
    /// A tank with the same name keeps its water up to its capacity. The water in
    /// all other tanks is lost.
    pub fn reduced_to_fit(&self, tanks: &WaterTanks) -> Self {
        let mut reduced = Self::default();
        for tank in tanks.iter() {
            reduced.insert(tank.key(), self.in_tank(tank).min(tank.capacity_liters));
        }
        reduced
    }

    /// Returns this water after a change of the total amount, up to the capacity
    /// of all tanks.
    ///
    /// The ratio between the tanks stays the same. When a tank is full, the rest
    /// goes to the other tanks in their ratio. Empty tanks get water only after
    /// all other tanks are full, and fill to the same share of their capacity.
    pub fn with_total(&self, total: WaterAmount, tanks: &WaterTanks) -> Self {
        let mut water = Self::default();
        let mut rest = total.0;
        let mut open: Vec<&WaterTank> = tanks.iter().collect();
        while !open.is_empty() {
            let all_empty = open.iter().all(|tank| self.in_tank(tank) == 0.);
            let weight = |tank: &WaterTank| match all_empty {
                true => tank.capacity_liters,
                false => self.in_tank(tank).min(tank.capacity_liters),
            };
            let scale = rest / open.iter().map(|tank| weight(tank)).sum::<f64>();
            let (full, others): (Vec<&WaterTank>, Vec<&WaterTank>) = open
                .iter()
                .partition(|tank| weight(tank) * scale >= tank.capacity_liters);
            if full.is_empty() {
                for tank in others {
                    water.insert(tank.key(), weight(tank) * scale);
                }
                break;
            }
            for tank in full {
                water.insert(tank.key(), tank.capacity_liters);
                rest -= tank.capacity_liters;
            }
            // The capacities can add up to slightly more than the total.
            rest = rest.max(0.);
            open = others;
        }
        water
    }

    /// Returns the water after a dump for a number of seconds.
    ///
    /// Each tank with a dump time loses water at a constant rate. The rate empties a
    /// full tank in its dump time. The water in all other tanks stays the same.
    pub fn after_dump(&self, seconds: f64, tanks: &WaterTanks) -> Self {
        let mut water = self.clone();
        for tank in tanks.iter() {
            if let Some(dump_time) = tank.dump_time_seconds() {
                let dumped = tank.capacity_liters * (seconds / dump_time);
                water.insert(tank.key(), self.in_tank(tank) - dumped);
            }
        }
        water
    }

    /// Returns the water that cannot dump in flight.
    pub fn after_complete_dump(&self, tanks: &WaterTanks) -> Self {
        let mut water = self.clone();
        for tank in tanks.iter().filter(|tank| tank.dump.is_some()) {
            water.insert(tank.key(), 0.);
        }
        water
    }

    /// Returns the water at several times of a complete dump, from the start to the end.
    ///
    /// The steps contain each time when a tank runs empty. They are empty if a tank with
    /// water can dump in flight, but its dump time is not known.
    pub fn dump_steps(&self, tanks: &WaterTanks) -> Vec<Self> {
        /// The steps while the same tanks dump. The path of the center of gravity between
        /// them is only slightly curved.
        const STEPS: u32 = 8;

        let tanks_with_water = tanks.iter().filter(|tank| self.in_tank(tank) > 0.);
        let dumping = tanks_with_water.filter(|tank| tank.dump.is_some());
        let empty_after = dumping.map(|tank| {
            Some(self.in_tank(tank) / tank.capacity_liters * tank.dump_time_seconds()?)
        });
        let Some(mut empty_after) = empty_after.collect::<Option<Vec<_>>>() else {
            return Vec::new();
        };
        empty_after.sort_by(f64::total_cmp);
        empty_after.dedup();

        let mut steps = vec![self.clone()];
        let mut start = 0.;
        for end in empty_after {
            let seconds =
                (1..=STEPS).map(|step| start + (end - start) * f64::from(step) / f64::from(STEPS));
            steps.extend(seconds.map(|seconds| self.after_dump(seconds, tanks)));
            start = end;
        }
        // Rounding errors can leave a very small amount in the last tank.
        steps.pop();
        steps.push(self.after_complete_dump(tanks));
        steps
    }

    /// Returns the seconds of a dump until the last tank with a dump time is empty.
    ///
    /// Returns `None` if no tank has a dump time.
    pub fn remaining_dump_seconds(&self, tanks: &WaterTanks) -> Option<f64> {
        tanks
            .iter()
            .filter_map(|tank| {
                let share = self.in_tank(tank) / tank.capacity_liters;
                Some(share * tank.dump_time_seconds()?)
            })
            .reduce(f64::max)
    }

    fn insert(&mut self, key: String, liters: f64) {
        if liters > 0. {
            self.0.insert(key, liters);
        } else {
            self.0.remove(&key);
        }
    }
}

/// A finite, nonnegative amount of water in liters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct WaterAmount(f64);

impl<'de> Deserialize<'de> for WaterAmount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        f64::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl TryFrom<f64> for WaterAmount {
    type Error = InvalidWaterAmount;

    fn try_from(liters: f64) -> Result<Self, Self::Error> {
        if liters.is_finite() && liters >= 0. {
            Ok(Self(liters))
        } else {
            Err(InvalidWaterAmount)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The amount of water must be finite and nonnegative")]
pub struct InvalidWaterAmount;

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use claims::{assert_err, assert_ok, assert_ok_eq};
    use serde_json::json;

    fn tanks(tanks: &[(&str, f64)]) -> WaterTanks {
        let tanks = tanks.iter().map(|(name, capacity_liters)| WaterTank {
            name: (*name).into(),
            capacity_liters: *capacity_liters,
            dump: None,
            arm_meters: None,
        });
        assert_ok!(tanks.collect::<Vec<_>>().try_into())
    }

    fn water(tanks: serde_json::Value) -> Water {
        assert_ok!(serde_json::from_value(tanks))
    }

    fn wing_tanks() -> WaterTanks {
        tanks(&[("Wing", 150.), ("Outer wing", 40.), ("Tail", 10.)])
    }

    /// Returns the liters in the wing, the outer wing, and the tail.
    #[track_caller]
    fn with_total(start: serde_json::Value, total: f64) -> [f64; 3] {
        let tanks = wing_tanks();
        let total = assert_ok!(total.try_into());
        let water = water(start).with_total(total, &tanks);
        let liters: Vec<_> = tanks.iter().map(|tank| water.in_tank(tank)).collect();
        assert_ok!(liters.try_into())
    }

    #[test]
    fn empty_tanks_fill_to_the_same_share_of_their_capacity() {
        assert_eq!(with_total(json!({}), 0.), [0., 0., 0.]);
        assert_eq!(with_total(json!({}), 100.), [75., 20., 5.]);
        assert_eq!(with_total(json!({}), 200.), [150., 40., 10.]);
        assert_eq!(with_total(json!({}), 1_000.), [150., 40., 10.]);
    }

    #[test]
    fn changed_total_keeps_the_ratio_between_the_tanks() {
        let start = json!({ "wing": 100., "outer wing": 10., "tail": 4. });
        assert_eq!(with_total(start.clone(), 57.), [50., 5., 2.]);
        assert_eq!(with_total(start.clone(), 114.), [100., 10., 4.]);
        assert_eq!(with_total(start.clone(), 142.5), [125., 12.5, 5.]);
        assert_eq!(with_total(start, 0.), [0., 0., 0.]);
    }

    #[test]
    fn rest_of_a_full_tank_goes_to_the_other_tanks() {
        let start = json!({ "wing": 100., "outer wing": 10., "tail": 2. });
        let [wing, outer_wing, tail] = with_total(start.clone(), 186.);
        assert_eq!(wing, 150.);
        assert_abs_diff_eq!(outer_wing, 30., epsilon = 1e-9);
        assert_abs_diff_eq!(tail, 6., epsilon = 1e-9);
        assert_eq!(with_total(start, 200.), [150., 40., 10.]);
    }

    #[test]
    fn empty_tanks_get_water_only_after_the_other_tanks_are_full() {
        let start = json!({ "wing": 100. });
        assert_eq!(with_total(start.clone(), 150.), [150., 0., 0.]);
        assert_eq!(with_total(start, 175.), [150., 20., 5.]);
    }

    #[test]
    fn reduced_water_fits_the_tanks_with_the_same_name() {
        let water = water(json!({ "Wing": 100., "Outer wing": 30., "Tail": 5. }));
        let reduced = water.reduced_to_fit(&tanks(&[("wing ", 80.), ("Tail", 10.), ("Trim", 5.)]));
        assert_eq!(
            assert_ok!(serde_json::to_value(reduced)),
            json!({ "wing": 80., "tail": 5. })
        );
        assert_eq!(
            water.reduced_to_fit(&WaterTanks::default()),
            Water::default()
        );
        assert_eq!(water.reduced_to_fit(&wing_tanks()), water);
    }

    #[test]
    fn water_accepts_only_finite_nonnegative_liters() {
        assert_ok_eq!(
            serde_json::from_value::<Water>(json!({ "Wing": 0. })),
            Water::default()
        );
        for liters in [json!(-1.), json!(null), json!("5")] {
            assert_err!(serde_json::from_value::<Water>(json!({ "Wing": liters })));
        }
        for liters in [-1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_err!(WaterAmount::try_from(liters));
        }
    }
}
