use sha2::{Digest, Sha384};

/// The name and the version of the signature format.
///
/// The challenge of each key is the same text. It shows that the key is for signed IGC files.
pub const LABEL: &str = "updraft-igc-1";

/// Returns the message that the key of a file signs.
///
/// The message is the label `updraft-igc-1:` and the SHA-384 of the signed text in lowercase
/// hexadecimal digits. `text` is the part of the file before the first `G` record. The **signed text**
/// has all lines of this part with their line ends, except the lines that the IGC specification
/// excludes from the signature:
///
/// - `HO` lines, which observers can add after the flight
/// - `M` and `N` lines
/// - `L` lines of other programs, which are all that do not start with `LXUP`
pub fn signed_message(text: &[u8]) -> String {
    let mut hash = Sha384::new();
    signed_lines(text).for_each(|line| hash.update(line));
    let digits: String = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{LABEL}:{digits}")
}

/// Returns the lines of the signed text with their line ends.
pub fn signed_lines(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    let lines = text.split_inclusive(|byte| *byte == b'\n');
    lines.filter(|line| is_signed(line))
}

pub fn is_signed(line: &[u8]) -> bool {
    match line {
        [b'H', b'O', ..] | [b'M' | b'N', ..] => false,
        [b'L', rest @ ..] => rest.starts_with(b"XUP"),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{OFFLINE, ONLINE, split_at_g_records};

    #[test]
    fn hashes_the_lines_of_real_files() {
        let (online, _) = split_at_g_records(ONLINE);
        let (offline, _) = split_at_g_records(OFFLINE);

        insta::assert_snapshot!(signed_message(online), @"updraft-igc-1:d734c93c4e8bc09ad8704d15a7a6262121520f1d220501fe03c792d64ba88ac2b99b863f6538cc9bff8565c8817f1f22");
        insta::assert_snapshot!(signed_message(offline), @"updraft-igc-1:0df7a9283310393b87e9d7d9b40f1fb722a9c73c35dae3cb5ff66484654069f5198ad4fb3d01f2898e51903cddfb8b83");
    }

    #[test]
    fn ignores_unsigned_lines_at_each_position() {
        let text = split_at_g_records(ONLINE).0;
        let lines: Vec<_> = text.split_inclusive(|byte| *byte == b'\n').collect();
        for unsigned in [
            "HO",
            "HOPLTPILOT:B",
            "M",
            "M01",
            "N1",
            "L",
            "LX",
            "LXU",
            "LPLT",
        ] {
            for index in 0..=lines.len() {
                let line = format!("{unsigned}\r\n");
                let (before, after) = lines.split_at(index);
                let extended = [&before.concat(), line.as_bytes(), &after.concat()].concat();
                assert_eq!(
                    signed_message(&extended),
                    signed_message(text),
                    "{line} at {index}"
                );
            }
        }
    }

    #[test]
    fn covers_a_change_of_each_signed_line() {
        let text = split_at_g_records(ONLINE).0;
        let lines: Vec<_> = text.split_inclusive(|byte| *byte == b'\n').collect();
        for index in 0..lines.len() {
            let mut changed = lines.clone();
            let line = [lines[index].trim_ascii_end(), b"0\r\n"].concat();
            changed[index] = &line;

            let mut other_line_end = lines.clone();
            let line = [lines[index].trim_ascii_end(), b"\n"].concat();
            other_line_end[index] = &line;

            let mut removed = lines.clone();
            let line = removed.remove(index);

            let mut added = lines.clone();
            added.insert(index, line);

            let mut moved = removed.clone();
            moved.insert((index + 1) % lines.len(), line);

            for lines in [changed, other_line_end, removed, added, moved] {
                assert_ne!(
                    signed_message(&lines.concat()),
                    signed_message(text),
                    "line {index}"
                );
            }
        }
    }

    #[test]
    fn covers_each_other_line_at_the_end() {
        let message = signed_message(b"AXUPK7M2QX\r\n");

        let others = [
            "", " ", "HF", "HP", "H", "Z", "LXUP", "lplt", "ho", "m", "n",
        ];
        for other in others {
            let text = format!("AXUPK7M2QX\r\n{other}\r\n");
            assert_ne!(signed_message(text.as_bytes()), message, "{other:?}");
        }
    }
}
