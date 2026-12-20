use crate::encode::{EncodeError, SentenceEncoder, optional_field};
use crate::field::{FieldsIter, finite_f64, text};
use updraft_units::{Angle, Length, Pressure, Speed};

/// Cambridge `!g` setting commands.
#[derive(Clone, Debug, PartialEq)]
pub struct CaiG {
    /// Settings in wire order, including unrecognized or malformed fields.
    pub settings: Vec<CaiSetting>,
}

/// One setting carried by a Cambridge `!g` command.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CaiSetting {
    /// MacCready setting.
    MacCready(Speed),
    /// Water-ballast fraction.
    Ballast(f64),
    /// Glider performance fraction after bug degradation.
    Bugs(f64),
    /// Altimeter pressure setting from the QNH compatibility extension.
    Qnh(Pressure),
    /// An unrecognized or malformed field, preserved verbatim.
    Other(Box<str>),
}

impl CaiG {
    pub fn parse(fields: FieldsIter<'_>) -> Self {
        Self {
            settings: fields.map(parse_setting).collect(),
        }
    }
}

fn parse_setting(field: &[u8]) -> CaiSetting {
    let Some((&kind, value)) = field.split_first() else {
        return CaiSetting::Other(text(field));
    };
    let Some(value) = finite_f64(value) else {
        return CaiSetting::Other(text(field));
    };

    match kind {
        b'm' => CaiSetting::MacCready(Speed::from_knots(value / 10.0)),
        b'b' => CaiSetting::Ballast(value / 10.0),
        b'u' => CaiSetting::Bugs(value / 100.0),
        b'q' => CaiSetting::Qnh(Pressure::from_hectopascals(value)),
        _ => CaiSetting::Other(text(field)),
    }
}

/// Cambridge `$PCAID` logger data.
#[derive(Clone, Debug, PartialEq)]
pub struct Pcaid {
    /// Whether the most recent point was written to the flight log (`L`/`N`).
    pub last_point_logged: Option<bool>,
    /// Pressure altitude.
    pub pressure_altitude: Option<Length>,
    /// Engine noise level reported by the 10-bit input.
    pub engine_noise_level: Option<u16>,
    /// Raw logger flags whose bit meanings are not documented.
    pub log_flags: Option<u32>,
}

impl Pcaid {
    pub fn parse(mut fields: FieldsIter<'_>) -> Self {
        Self {
            last_point_logged: match fields.bytes() {
                Some(b"L") => Some(true),
                Some(b"N") => Some(false),
                _ => None,
            },
            pressure_altitude: fields.f64().map(Length::from_meters),
            engine_noise_level: fields.u16(),
            log_flags: fields
                .bytes()
                .and_then(|field| btoi::btou::<u32>(field).ok()),
        }
    }
}

impl TryFrom<&Pcaid> for Vec<u8> {
    type Error = EncodeError;

    fn try_from(pcaid: &Pcaid) -> Result<Self, Self::Error> {
        let mut sentence = SentenceEncoder::new("PCAID");
        sentence.field(match pcaid.last_point_logged {
            Some(true) => "L",
            Some(false) => "N",
            None => "",
        });
        let pressure_altitude = pcaid.pressure_altitude.map(Length::as_meters);
        sentence.field(&optional_field(pressure_altitude));
        sentence.field(&optional_field(pcaid.engine_noise_level));
        sentence.field(&optional_field(pcaid.log_flags));
        Ok(sentence.finish())
    }
}

/// Cambridge `!w` flight data.
#[derive(Clone, Debug, PartialEq)]
pub struct CaiW {
    /// Direction of the wind vector.
    pub wind_vector_direction: Option<Angle>,
    /// Wind speed.
    pub wind_speed: Option<Speed>,
    /// Age of the wind solution in seconds.
    pub wind_age_seconds: Option<u32>,
    /// Along-track wind component, positive for a tailwind.
    pub tailwind_component: Option<Speed>,
    /// Altitude corrected for the transmitted QNH.
    pub true_altitude: Option<Length>,
    /// Altimeter pressure setting.
    pub qnh: Option<Pressure>,
    /// True airspeed.
    pub true_airspeed: Option<Speed>,
    /// Instantaneous total-energy vario.
    pub vario: Option<Speed>,
    /// Averaged total-energy vario.
    pub average_vario: Option<Speed>,
    /// Relative vario.
    pub relative_vario: Option<Speed>,
    /// MacCready setting.
    pub mac_cready: Option<Speed>,
    /// Water-ballast fraction.
    pub ballast: Option<f64>,
    /// Glider performance fraction after bug degradation.
    pub bugs: Option<f64>,
}

impl CaiW {
    pub fn parse(mut fields: FieldsIter<'_>) -> Self {
        Self {
            wind_vector_direction: fields.f64().map(Angle::from_degrees),
            wind_speed: fields
                .f64()
                .map(|value| Speed::from_meters_per_second(value / 10.0)),
            wind_age_seconds: fields
                .bytes()
                .and_then(|field| btoi::btou::<u32>(field).ok()),
            tailwind_component: fields
                .f64()
                .map(|value| Speed::from_meters_per_second((500.0 - value) / 10.0)),
            true_altitude: fields
                .f64()
                .map(|value| Length::from_meters(value - 1000.0)),
            qnh: fields.f64().map(Pressure::from_hectopascals),
            true_airspeed: fields
                .f64()
                .map(|value| Speed::from_meters_per_second(value / 100.0)),
            vario: vario(&mut fields),
            average_vario: vario(&mut fields),
            relative_vario: vario(&mut fields),
            mac_cready: fields.f64().map(|value| Speed::from_knots(value / 10.0)),
            ballast: fields.f64().map(|value| value / 100.0),
            bugs: fields.f64().map(|value| value / 100.0),
        }
    }
}

fn vario(fields: &mut FieldsIter<'_>) -> Option<Speed> {
    fields
        .f64()
        .map(|value| Speed::from_knots((value - 200.0) / 10.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::encode_sentence;
    use crate::{Message, Step, parse};
    use claims::assert_ok;

    #[test]
    fn encodes_complete_pcaid_sentence() {
        insta::assert_snapshot!(encode_sentence(&complete_pcaid()));
    }

    #[test]
    fn encodes_pcaid_sentence_with_empty_optional_fields() {
        let pcaid = Pcaid {
            last_point_logged: None,
            pressure_altitude: None,
            engine_noise_level: Some(12),
            log_flags: None,
        };

        insta::assert_snapshot!(encode_sentence(&pcaid));
    }

    #[test]
    fn parses_encoded_pcaid_sentence() {
        let expected = complete_pcaid();
        let sentence = assert_ok!(Vec::<u8>::try_from(&expected));
        let mut input = sentence.as_slice();

        let actual = match parse(&mut input) {
            Step::Frame(Message::Pcaid(pcaid)) => pcaid,
            step => panic!("expected encoded PCAID frame, got {step:?}"),
        };

        assert_eq!(actual, expected);
    }

    fn complete_pcaid() -> Pcaid {
        Pcaid {
            last_point_logged: Some(false),
            pressure_altitude: Some(Length::from_meters(1543.2)),
            engine_noise_level: Some(345),
            log_flags: Some(42),
        }
    }

    #[test]
    fn malformed_settings_remain_verbatim() {
        let settings = CaiG::parse(FieldsIter::new(b"mnan,binf,u-inf,qnope,m,"));
        let expected = ["mnan", "binf", "u-inf", "qnope", "m", ""]
            .map(|field| CaiSetting::Other(field.into()));

        assert_eq!(settings.settings, expected);
    }
}
