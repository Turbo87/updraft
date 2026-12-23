use crate::VerifyError;
use crate::signed_text::is_signed;
use base64::prelude::*;
use std::collections::HashSet;

/// The number of bytes of a line without its line end. Some programs read a longer line as two lines.
const MAX_LINE_LENGTH: usize = 999;

const LINE_END: &[u8] = b"\r\n";

/// The parts of a file that obeys the rules for the lines.
#[derive(Debug)]
pub struct SignedFile<'a> {
    /// The lines before the first `G` record, with their line ends.
    pub text: &'a [u8],
    /// The decoded content of the `G` records.
    pub content: Vec<u8>,
}

/// A rule that one line of the file breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LineError {
    #[error("the line does not end with CRLF")]
    LineEnd,
    #[error("the line has more than {MAX_LINE_LENGTH} bytes")]
    TooLong,
    #[error("the line is not UTF-8")]
    NotUtf8,
    /// The line has a control character or a line separator of Unicode. Some programs start a new
    /// line there, so this can hide a record.
    #[error("the line has a control character")]
    ControlCharacter,
    /// The line follows the `G` records, and it is neither empty nor an `L` line of another program.
    #[error("the line must not follow the `G` records")]
    AfterSignature,
    /// An `HO` line has the code of an `HF` line, for example `HODTE`. Some programs use its value in
    /// place of the signed one.
    #[error("the `HO` line repeats the code of an `HF` line")]
    RepeatedCode,
}

impl<'a> SignedFile<'a> {
    pub fn parse(file: &'a [u8]) -> Result<Self, VerifyError> {
        let lines: Vec<_> = file.split_inclusive(|byte| *byte == b'\n').collect();
        let is_g_record = |line: &&[u8]| line.starts_with(b"G");
        let start = lines.iter().position(is_g_record);
        let (text, rest) = lines.split_at(start.ok_or(VerifyError::NotSigned)?);
        let count = rest.iter().take_while(|line| is_g_record(line)).count();
        let records = &rest[..count];

        for (index, line) in lines.iter().enumerate() {
            let is_after = index >= text.len() + count;
            check_line(line, is_after).map_err(|error| error.at(index))?;
        }
        if let Some(index) = repeated_code(text) {
            return Err(LineError::RepeatedCode.at(index));
        }

        let base64 = records.iter().filter_map(|line| {
            let line = line.strip_prefix(b"G")?;
            line.strip_suffix(LINE_END)
        });
        let content = BASE64_STANDARD.decode(base64.collect::<Vec<_>>().concat());
        let text_length = text.iter().map(|line| line.len()).sum();
        Ok(Self {
            text: &file[..text_length],
            content: content.map_err(|_| VerifyError::Base64)?,
        })
    }
}

impl LineError {
    /// Adds the position of the line. `index` counts from 0.
    fn at(self, index: usize) -> VerifyError {
        VerifyError::Line {
            number: index + 1,
            error: self,
        }
    }
}

/// Checks the rules for a line with its line end.
///
/// `is_after_signature` is true for the lines after the `G` records. Other programs add their lines
/// there, also in Latin-1 or in a code page of Windows.
fn check_line(line: &[u8], is_after_signature: bool) -> Result<(), LineError> {
    let line = line.strip_suffix(LINE_END).ok_or(LineError::LineEnd)?;
    if line.len() > MAX_LINE_LENGTH {
        return Err(LineError::TooLong);
    }
    let is_forbidden = |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}');
    let has_forbidden = match str::from_utf8(line) {
        Ok(text) => text.contains(is_forbidden),
        // The bytes from 0x80 to 0x9f are letters in the code pages of Windows. In Latin-1, only 0x85
        // of them is a line end.
        Err(_) if is_after_signature => {
            let is_forbidden = |byte: &u8| byte.is_ascii_control() || *byte == 0x85;
            line.iter().any(is_forbidden)
        }
        Err(_) => return Err(LineError::NotUtf8),
    };
    if has_forbidden {
        return Err(LineError::ControlCharacter);
    }
    let is_of_other_program = line.starts_with(b"L") && !is_signed(line);
    if is_after_signature && !line.is_empty() && !is_of_other_program {
        return Err(LineError::AfterSignature);
    }
    Ok(())
}

/// Returns the index of the first `HO` line with the code of an `HF` line.
///
/// The case of the code does not matter, so `HOdte` also repeats `HFDTE`.
fn repeated_code(lines: &[&[u8]]) -> Option<usize> {
    let codes = lines.iter().filter_map(|line| code(line, b"HF"));
    let codes: HashSet<_> = codes.collect();
    lines
        .iter()
        .position(|line| code(line, b"HO").is_some_and(|code| codes.contains(&code)))
}

/// Returns the three-letter code of an `H` line from this source, in capital letters.
fn code(line: &[u8], source: &[u8]) -> Option<[u8; 3]> {
    let code = line.strip_prefix(source)?.first_chunk::<3>()?;
    Some(code.map(|byte| byte.to_ascii_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ONLINE, assert_no_panic, split_at_g_records};
    use claims::{assert_err_eq, assert_ok, assert_ok_eq};

    /// A file with two `G` records that contain the bytes `updraft`.
    const FILE: &str = "AXUPK7M2QX\r\nHFPLTPILOT:Zoë\r\nGdXBk\r\nGcmFmdA==\r\n";

    fn parse(file: impl AsRef<[u8]>) -> Result<(), VerifyError> {
        SignedFile::parse(file.as_ref()).map(|_| ())
    }

    #[track_caller]
    fn assert_line_error(file: impl AsRef<[u8]>, number: usize, error: LineError) {
        assert_err_eq!(parse(file), VerifyError::Line { number, error });
    }

    #[test]
    fn splits_the_file() {
        let file = assert_ok!(SignedFile::parse(FILE.as_bytes()));
        assert_eq!(file.text, "AXUPK7M2QX\r\nHFPLTPILOT:Zoë\r\n".as_bytes());
        assert_eq!(file.content, b"updraft");

        let file = assert_ok!(SignedFile::parse(ONLINE));
        assert_eq!(file.text, split_at_g_records(ONLINE).0);
    }

    #[test]
    fn needs_a_g_record() {
        assert_err_eq!(parse(""), VerifyError::NotSigned);
        assert_err_eq!(parse("AXUPK7M2QX\r\n"), VerifyError::NotSigned);
    }

    #[test]
    fn needs_crlf_at_each_line() {
        assert_line_error(FILE.replace("\r\n", "\n"), 1, LineError::LineEnd);
        assert_line_error(FILE.replace("ë\r\n", "ë\n"), 2, LineError::LineEnd);
        assert_line_error(FILE.trim_end(), 4, LineError::LineEnd);
        assert_line_error(format!("{FILE}\n"), 5, LineError::LineEnd);
        assert_line_error(format!("{FILE}LPLTA"), 5, LineError::LineEnd);
        assert_line_error(
            FILE.replace("\r\n", "\r\r\n"),
            1,
            LineError::ControlCharacter,
        );
        assert_err_eq!(parse(FILE.replace("\r\n", "\r")), VerifyError::NotSigned);
    }

    #[test]
    fn limits_the_length_of_each_line() {
        for (length, is_valid) in [(999, true), (1000, false)] {
            let line = format!("{:A<length$}\r\n", "LPLT");
            for (number, file) in [(1, line.clone() + FILE), (5, FILE.to_owned() + &line)] {
                if is_valid {
                    assert_ok!(parse(file));
                } else {
                    assert_line_error(file, number, LineError::TooLong);
                }
            }
        }

        // The limit counts bytes and not characters.
        let line = format!("L{}\r\n", "ë".repeat(500));
        assert_line_error(line + FILE, 1, LineError::TooLong);
    }

    #[test]
    fn rejects_control_characters_in_each_line() {
        for c in [
            '\0', '\t', '\r', '\u{b}', '\u{1c}', '\u{7f}', '\u{85}', '\u{2028}', '\u{2029}',
        ] {
            let line = format!("LPLT{c}B1346234430000S17000000EA0042000432\r\n");
            assert_line_error(line.clone() + FILE, 1, LineError::ControlCharacter);
            assert_line_error(FILE.to_owned() + &line, 5, LineError::ControlCharacter);
        }
    }

    #[test]
    fn allows_other_encodings_only_after_the_signature() {
        // `Zoë` in Latin-1 and `Boštjan` in Windows-1250.
        for line in [&b"LSTRPILOT:Zo\xeb\r\n"[..], b"LSTRPILOT:Bo\x9atjan\r\n"] {
            assert_ok!(parse([FILE.as_bytes(), line].concat()));
            assert_line_error([line, FILE.as_bytes()].concat(), 1, LineError::NotUtf8);
        }

        // Some programs start a new line at these bytes. The last one is a line end in Latin-1.
        for line in [
            b"LSTR\x0bB\xeb\r\n",
            b"LSTR\rB\xeb\r\n",
            b"LSTR\x85B\xeb\r\n",
        ] {
            let file = [FILE.as_bytes(), line].concat();
            assert_line_error(file, 5, LineError::ControlCharacter);
        }
    }

    #[test]
    fn allows_only_empty_lines_and_lines_of_other_programs_after_the_signature() {
        for line in ["", "L", "LPLT", "LXU", "LSEEYOU TSK"] {
            assert_ok!(parse(format!("{FILE}{line}\r\n")), "{line}");
        }
        for line in [
            "LXUP",
            "LXUPEND:STOPPED",
            "HOPLT",
            "B",
            "M",
            "N",
            " ",
            "l",
            "GdXBk",
        ] {
            let file = format!("{FILE}\r\n{line}\r\n");
            assert_line_error(file, 6, LineError::AfterSignature);
        }
    }

    #[test]
    fn rejects_an_ho_line_with_the_code_of_an_hf_line() {
        for line in ["HOPLT", "HOPLTPILOT:B", "HOplt"] {
            assert_line_error(format!("{line}\r\n{FILE}"), 1, LineError::RepeatedCode);
            let file = FILE.replacen('G', &format!("{line}\r\nG"), 1);
            assert_line_error(file, 3, LineError::RepeatedCode);
        }
        for line in ["HOCID:AB", "HOPL", "HO", "HOCIDPLT"] {
            assert_ok!(parse(format!("{line}\r\n{line}\r\n{FILE}")), "{line}");
        }
    }

    #[test]
    fn decodes_strict_base64() {
        let content = |base64: &str| {
            let file = format!("AXUPK7M2QX\r\nG{base64}\r\n");
            SignedFile::parse(file.as_bytes()).map(|file| file.content)
        };
        assert_ok_eq!(content("dXBkcmFmdA=="), b"updraft");
        assert_ok_eq!(content(""), b"");
        for base64 in [
            "dXBkcmFmdA",
            "dXBkcmFmdB==",
            "dXBkcmFmdA== ",
            "dXBk-mFm",
            "dXBkcmFmdA==dXBk",
        ] {
            assert_err_eq!(content(base64), VerifyError::Base64);
        }
    }

    #[test]
    fn cut_or_changed_files_do_not_panic() {
        assert_no_panic(FILE.as_bytes(), |file| _ = SignedFile::parse(file));
    }
}
