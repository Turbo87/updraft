use sha2::{Digest, Sha384};

/// The name and the version of the signature format.
const LABEL: &str = "updraft-igc-1";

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
fn signed_lines(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    let lines = text.split_inclusive(|byte| *byte == b'\n');
    lines.filter(|line| is_signed(line))
}

fn is_signed(line: &[u8]) -> bool {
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
    fn ignores_the_lines_that_are_not_signed() {
        let text = b"AXUPK7M2QX\r\nHFPLTPILOT:A\r\nLXUPEND:STOPPED\r\n";
        let extended = b"HOPLTPILOT:B\r\nAXUPK7M2QX\r\nM01\r\nHFPLTPILOT:A\r\nN1\r\nLPLTB\r\nLXU\r\nL\r\nLXUPEND:STOPPED\r\nHO\r\n";

        assert_eq!(signed_message(extended), signed_message(text));
    }

    #[test]
    fn includes_all_other_lines_and_the_line_ends() {
        let message = signed_message(b"AXUPK7M2QX\r\n");

        let others = [
            "", " ", "HF", "HP", "H", "Z", "LXUP", "lplt", "ho", "m", "n",
        ];
        for other in others {
            let text = format!("AXUPK7M2QX\r\n{other}\r\n");
            assert_ne!(signed_message(text.as_bytes()), message, "{other:?}");
        }
        assert_ne!(signed_message(b"AXUPK7M2QX\n"), message);
    }
}
