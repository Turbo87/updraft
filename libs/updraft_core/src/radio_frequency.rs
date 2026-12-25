use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// The channel of an aeronautical voice radio.
///
/// The text form is the frequency in MHz with three decimal places, such as `123.505`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(type = "string"))]
pub struct RadioFrequency {
    kilohertz: u32,
}

impl FromStr for RadioFrequency {
    type Err = InvalidRadioFrequency;

    /// Parses a frequency in MHz with any number of decimal places, and rounds it to 1 kHz.
    fn from_str(megahertz: &str) -> Result<Self, InvalidRadioFrequency> {
        let megahertz: f64 = megahertz.parse().map_err(|_| InvalidRadioFrequency)?;
        // The conversion of a value that does not fit gives a value outside the band.
        let kilohertz = (megahertz * 1_000.).round() as u32;
        let in_band = (118_000..137_000).contains(&kilohertz);
        in_band
            .then_some(Self { kilohertz })
            .ok_or(InvalidRadioFrequency)
    }
}

impl fmt::Display for RadioFrequency {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { kilohertz } = self;
        write!(formatter, "{}.{:03}", kilohertz / 1_000, kilohertz % 1_000)
    }
}

impl Serialize for RadioFrequency {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for RadioFrequency {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let megahertz = String::deserialize(deserializer)?;
        megahertz.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Radio frequency must be at least 118 MHz and less than 137 MHz")]
pub struct InvalidRadioFrequency;

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err_eq, assert_ok};

    #[test]
    fn text_has_three_decimal_places() {
        for (text, expected) in [
            ("118", "118.000"),
            ("123.5", "123.500"),
            ("123.505", "123.505"),
            ("136.990", "136.990"),
        ] {
            let frequency: RadioFrequency = assert_ok!(text.parse());
            assert_eq!(frequency.to_string(), expected);
        }
    }

    #[test]
    fn text_outside_the_band_or_without_a_number_is_invalid() {
        for text in [
            "", "117.995", "137", "-123.5", "NaN", "inf", "123,5", "D-1234",
        ] {
            assert_err_eq!(text.parse::<RadioFrequency>(), InvalidRadioFrequency);
        }
    }
}
