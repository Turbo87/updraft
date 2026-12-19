use std::borrow::Cow;
use std::fmt::Write as _;
use std::io::Read as _;
use std::time::Duration;

use claims::{assert_err, assert_ok};
use flate2::read::GzDecoder;
use pcap_file::DataLink;
use pcap_file::pcapng::blocks::enhanced_packet::{EnhancedPacketBlock, EnhancedPacketOption};
use pcap_file::pcapng::blocks::interface_description::InterfaceDescriptionBlock;
use pcap_file::pcapng::{PcapNgBlock, PcapNgWriter};

use super::{ReadError, Reader, is_debug_recording};
use crate::{Dissector, Writer, exported_pdu};

const START: Duration = Duration::from_secs(1_765_288_800);

/// Returns a compressed recording of two external devices and the internal GPS.
fn recording() -> Vec<u8> {
    let mut writer = assert_ok!(Writer::new(Vec::new(), "Updraft 1.2.3"));
    let flarm = assert_ok!(writer.add_interface(r#"{"transport":"tcp","position":0}"#));
    let gps = assert_ok!(writer.add_interface(r#"{"transport":"internal","sensor":"gps"}"#));
    let nmea = Dissector::Nmea0183Stream;
    assert_ok!(writer.write_packet(flarm, START, nmea, b"$PFLAU,0,1,1,1,0,,0,,*63\r\n$GPR"));
    let at = START + Duration::from_micros(1_234_567);
    let fix = br#"{"latitudeDegrees":47.5}"#;
    assert_ok!(writer.write_packet(gps, at, Dissector::Json, fix));
    let vario = assert_ok!(writer.add_interface(r#"{"transport":"bluetooth","position":1}"#));
    assert_ok!(writer.write_packet(vario, at, nmea, b"$LXWP0,\xff"));
    let earlier = START + Duration::from_secs(1);
    assert_ok!(writer.write_packet(flarm, earlier, nmea, b"MC"));
    assert_ok!(writer.finish())
}

fn decompress(compressed: &[u8]) -> Vec<u8> {
    let mut pcapng = Vec::new();
    assert_ok!(GzDecoder::new(compressed).read_to_end(&mut pcapng));
    pcapng
}

/// Describes each packet on one line, and then the error or the end of the file.
fn summarize(file: &[u8]) -> String {
    let mut reader = match Reader::new(file) {
        Ok(reader) => reader,
        Err(error) => return format!("cannot open: {error}"),
    };
    let mut summary = String::new();
    loop {
        match reader.next_packet() {
            Ok(Some(packet)) => writeln!(
                summary,
                "{} {:?} {:?} {:?}",
                reader.description(packet.interface),
                packet.timestamp,
                packet.dissector,
                String::from_utf8_lossy(&packet.data),
            )
            .unwrap(),
            Ok(None) => return summary + "end",
            Err(error) => return format!("{summary}{error}"),
        }
    }
}

#[test]
fn reads_the_packets_of_the_writer() {
    let compressed = recording();

    insta::assert_snapshot!(summarize(&compressed), @r#"
    {"transport":"tcp","position":0} 1765288800s Nmea0183Stream "$PFLAU,0,1,1,1,0,,0,,*63\r\n$GPR"
    {"transport":"internal","sensor":"gps"} 1765288801.234567s Json "{\"latitudeDegrees\":47.5}"
    {"transport":"bluetooth","position":1} 1765288801.234567s Nmea0183Stream "$LXWP0,�"
    {"transport":"tcp","position":0} 1765288801s Nmea0183Stream "MC"
    end
    "#);
    assert_eq!(summarize(&decompress(&compressed)), summarize(&compressed));
}

#[test]
fn cut_file_gives_the_packets_before_the_cut() {
    let mut writer = assert_ok!(Writer::new(Vec::new(), "Updraft"));
    let device = assert_ok!(writer.add_interface("device"));
    assert_ok!(writer.write_packet(device, START, Dissector::Nmea0183Stream, b"flushed"));
    assert_ok!(writer.flush());
    let cut = writer.pcapng.get_ref().get_ref().clone();

    insta::assert_snapshot!(summarize(&cut), @r#"
    device 1765288800s Nmea0183Stream "flushed"
    the file is damaged or cut
    "#);
}

#[test]
fn damaged_file_gives_the_packets_before_the_damage() {
    let mut pcapng = decompress(&recording());
    let last_length = pcapng.len() - 4;
    let cut = summarize(&pcapng[..last_length]);
    pcapng[last_length] ^= 1;

    assert_eq!(summarize(&pcapng), cut);
    insta::assert_snapshot!(summarize(&pcapng), @r#"
    {"transport":"tcp","position":0} 1765288800s Nmea0183Stream "$PFLAU,0,1,1,1,0,,0,,*63\r\n$GPR"
    {"transport":"internal","sensor":"gps"} 1765288801.234567s Json "{\"latitudeDegrees\":47.5}"
    {"transport":"bluetooth","position":1} 1765288801.234567s Nmea0183Stream "$LXWP0,�"
    the file is damaged or cut
    "#);
}

#[test]
fn wrong_checksum_gives_all_packets_before_the_error() {
    let mut compressed = recording();
    let complete = summarize(&compressed);
    let checksum = compressed.len() - 8;
    compressed[checksum] ^= 1;

    let expected = complete.replace("end", "the file is damaged or cut");
    assert_eq!(summarize(&compressed), expected);
}

#[test]
fn second_section_is_an_error_also_in_a_second_gzip_member() {
    let compressed = recording();
    let pcapng = decompress(&compressed);
    let complete = summarize(&compressed);

    let expected = complete.replace("end", "the file has more than one section");
    assert_eq!(summarize(&compressed.repeat(2)), expected);
    assert_eq!(summarize(&pcapng.repeat(2)), expected);
}

#[test]
fn skips_outbound_packets_and_unknown_data() {
    let mut pcapng = assert_ok!(PcapNgWriter::new(Vec::new()));
    for linktype in [DataLink::WIRESHARK_UPPER_PDU, DataLink::ETHERNET] {
        let interface = InterfaceDescriptionBlock {
            linktype,
            snaplen: 0,
            options: Vec::new(),
        };
        assert_ok!(pcapng.write_block(&interface.into_block()));
    }
    let nmea = |data: &[u8]| exported_pdu(Dissector::Nmea0183Stream, data);
    let mut other_dissector = nmea(b"other dissector");
    other_dissector[4] = b'N';
    // The tag 20 is the source address, which comes before the dissector name here.
    let other_tag = [&[0, 20, 0, 4, 127, 0, 0, 1], nmea(b"other tag").as_slice()].concat();
    for (interface_id, flags, data) in [
        (0, 0b10, nmea(b"outbound")),
        (1, 0b01, nmea(b"other link type")),
        (0, 0b01, other_dissector),
        (0, 0b01, vec![0, 12, 0xff, 0xff]),
        (0, 0b01, Vec::new()),
        (0, 0b01, nmea(b"inbound")),
        (0, 0b00, other_tag),
    ] {
        let packet = EnhancedPacketBlock {
            interface_id,
            timestamp: START,
            original_len: data.len() as u32,
            data: Cow::Owned(data),
            options: vec![EnhancedPacketOption::Flags(flags)],
        };
        assert_ok!(pcapng.write_block(&packet.into_block()));
    }

    insta::assert_snapshot!(summarize(&pcapng.into_inner()), @r#"
     1765288800s Nmea0183Stream "inbound"
     1765288800s Nmea0183Stream "other tag"
    end
    "#);
}

#[test]
fn stops_at_the_size_limit() {
    let pcapng = decompress(&recording());
    let size = pcapng.len() as u64;
    for max_size in [size - 1, size / 2] {
        let mut reader = assert_ok!(Reader::with_max_size(pcapng.as_slice(), max_size));
        let error = loop {
            if let Err(error) = reader.next_packet() {
                break error;
            }
        };
        std::assert_matches!(error, ReadError::TooLarge);
    }
}

#[test]
fn recognizes_debug_recordings_and_rejects_other_files() {
    let compressed = recording();
    assert!(is_debug_recording(&compressed));
    assert!(is_debug_recording(&decompress(&compressed)));
    for text in ["", "$GPRMC,120000.00,A\r\n", "AXXX\r\nHFDTE010126\r\n"] {
        assert!(!is_debug_recording(text.as_bytes()));
        assert_err!(Reader::new(text.as_bytes()).map(drop));
    }
}

#[test]
fn damaged_files_do_not_panic() {
    let compressed = recording();
    for file in [decompress(&compressed), compressed] {
        for index in 0..file.len() {
            summarize(&file[..index]);
            for value in [0, 1, 0x7f, 0x80, 0xff] {
                let mut damaged = file.clone();
                damaged[index] = value;
                summarize(&damaged);
            }
        }
    }
}
