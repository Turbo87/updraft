//! The times of the flight in the signed text.

use crate::signed_text::signed_lines;
use igcfile::{Line, Policy, Reader, Record};
use std::time::Duration;
use time::UtcDateTime;

/// Returns the UTC time of the first valid fix in the signed text.
///
/// Returns `None` when no valid fix has a date.
pub fn first_valid_fix(text: &[u8]) -> Option<UtcDateTime> {
    let mut lines = read_lines(text);
    lines.find_map(|line| match line.record {
        Record::B(fix) if fix.valid => UtcDateTime::try_from(line.timestamp?).ok(),
        _ => None,
    })
}

/// Reads the signed lines that have a date or a time, and ignores the ones that are not valid.
///
/// The date comes from the `HFDTE` line. A `B` record with an earlier time than the one before it
/// starts the next day.
fn read_lines(text: &[u8]) -> impl Iterator<Item = Line> {
    let codes: [&[u8]; 3] = [b"HFDTE", b"I", b"B"];
    let lines = signed_lines(text).filter(|line| codes.iter().any(|code| line.starts_with(code)));
    let policy = Policy::strict().rollover_after(Duration::ZERO);
    Reader::new(lines.collect::<Vec<_>>().concat(), policy).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ONLINE, assert_no_panic, split_at_g_records};
    use claims::{assert_none, assert_some_eq};
    use time::macros::utc_datetime;

    const DATE: &str = "HFDTEDATE:231226,01\r\n";

    fn fix(time: &str, validity: char) -> String {
        format!("B{time}4430000S17000000E{validity}0042000432\r\n")
    }

    #[test]
    fn finds_the_first_fix_of_a_real_file() {
        let (text, _) = split_at_g_records(ONLINE);
        assert_some_eq!(first_valid_fix(text), utc_datetime!(2026-12-23 13:46:03));
    }

    #[test]
    fn ignores_fixes_that_are_not_valid() {
        let text = [DATE, &fix("134603", 'V'), &fix("134604", 'A')].concat();
        assert_some_eq!(
            first_valid_fix(text.as_bytes()),
            utc_datetime!(2026-12-23 13:46:04)
        );

        let text = [DATE, &fix("134603", 'V')].concat();
        assert_none!(first_valid_fix(text.as_bytes()));
    }

    #[test]
    fn an_earlier_time_starts_the_next_day() {
        let text = [DATE, &fix("235959", 'V'), &fix("000000", 'A')].concat();
        assert_some_eq!(
            first_valid_fix(text.as_bytes()),
            utc_datetime!(2026-12-24 0:00)
        );

        let text = [
            DATE,
            &fix("134604", 'V'),
            &fix("134603", 'V'),
            &fix("134602", 'A'),
        ];
        let time = utc_datetime!(2026-12-25 13:46:02);
        assert_some_eq!(first_valid_fix(text.concat().as_bytes()), time);
    }

    #[test]
    fn needs_a_signed_date() {
        for date in ["", "HODTEDATE:231226,01\r\n", "HFDTEDATE:321326,01\r\n"] {
            let text = date.to_owned() + &fix("134603", 'A');
            assert_none!(first_valid_fix(text.as_bytes()), "{date}");
        }
    }

    #[test]
    fn ignores_large_numbers_in_other_lines() {
        for offset in ["1000000", "21474836.75", "-99999999999"] {
            let zone = format!("HFTZNTIMEZONE:{offset}\r\n");
            let text = [DATE, &zone, &fix("134603", 'A')].concat();
            assert_some_eq!(
                first_valid_fix(text.as_bytes()),
                utc_datetime!(2026-12-23 13:46:03)
            );
        }
    }

    #[test]
    fn cut_or_changed_text_does_not_panic() {
        let layout = "I013638TDS\r\n";
        let fixes = fix("235959", 'V') + "B0000004430000S17000000EA0042000432123\r\n";
        let text = [DATE, layout, &fixes].concat();
        assert_no_panic(text.as_bytes(), |text| _ = first_valid_fix(text));
    }
}
