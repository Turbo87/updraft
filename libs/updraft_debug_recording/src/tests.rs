use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::{self, Read, Write};
use std::rc::Rc;
use std::time::Duration;

use claims::{assert_ok, assert_some_eq};
use flate2::read::GzDecoder;
use pcap_file::pcapng::blocks::enhanced_packet::EnhancedPacketOption;
use pcap_file::pcapng::blocks::interface_description::InterfaceDescriptionOption;
use pcap_file::pcapng::blocks::section_header::SectionHeaderOption;
use pcap_file::pcapng::{Block, PcapNgReader};

use super::{Dissector, Writer};

const EXPORTED_PDU_DISSECTOR_NAME: u16 = 12;
const EXPORTED_PDU_END: u16 = 0;

/// A `Vec<u8>` that a test can read while a [`Writer`] owns it.
#[derive(Clone, Default)]
struct SharedBuffer(Rc<RefCell<Vec<u8>>>);

impl SharedBuffer {
    fn bytes(&self) -> Vec<u8> {
        self.0.borrow().clone()
    }
}

impl Write for SharedBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Decompresses a complete gzip member.
fn decompress(compressed: &[u8]) -> Vec<u8> {
    let mut pcapng = Vec::new();
    assert_ok!(GzDecoder::new(compressed).read_to_end(&mut pcapng));
    pcapng
}

/// Decompresses a gzip member without a trailer up to its end.
fn decompress_cut(compressed: &[u8]) -> Vec<u8> {
    let mut decoder = GzDecoder::new(compressed);
    let mut pcapng = Vec::new();
    let mut buffer = [0; 1024];
    loop {
        match decoder.read(&mut buffer) {
            Ok(0) => panic!("cut gzip member has a trailer"),
            Ok(read) => pcapng.extend_from_slice(&buffer[..read]),
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return pcapng,
            Err(error) => panic!("gzip member cannot be decompressed: {error}"),
        }
    }
}

/// Splits an Upper PDU payload into its dissector name and its data.
fn split_exported_pdu(payload: &[u8]) -> (String, &[u8]) {
    let tag = |offset: usize| u16::from_be_bytes([payload[offset], payload[offset + 1]]);
    assert_eq!(tag(0), EXPORTED_PDU_DISSECTOR_NAME);
    let name_len = usize::from(tag(2));
    let name = &payload[4..4 + name_len];
    let name = String::from_utf8(name.to_vec()).unwrap();
    let end = 4 + name_len;
    assert_eq!(tag(end), EXPORTED_PDU_END);
    assert_eq!(tag(end + 2), 0);
    (name, &payload[end + 4..])
}

/// Describes each block of a pcapng stream on one line.
fn summarize(pcapng: &[u8]) -> String {
    let mut reader = assert_ok!(PcapNgReader::new(pcapng));
    let mut summary = String::new();

    for option in &reader.section().options {
        if let SectionHeaderOption::UserApplication(name) = option {
            writeln!(summary, "section user_application={name:?}").unwrap();
        }
    }

    while let Some(block) = reader.next_block() {
        match assert_ok!(block).0 {
            Block::InterfaceDescription(interface) => {
                let descriptions: Vec<_> = interface
                    .options
                    .iter()
                    .filter_map(|option| match option {
                        InterfaceDescriptionOption::IfDescription(text) => Some(text),
                        _ => None,
                    })
                    .collect();
                writeln!(
                    summary,
                    "interface linktype={:?} snaplen={} description={descriptions:?}",
                    interface.linktype, interface.snaplen,
                )
                .unwrap();
            }
            Block::EnhancedPacket(packet) => {
                let flags: Vec<_> = packet
                    .options
                    .iter()
                    .filter_map(|option| match option {
                        EnhancedPacketOption::Flags(flags) => Some(*flags),
                        _ => None,
                    })
                    .collect();
                assert_eq!(packet.original_len as usize, packet.data.len());
                let (dissector, data) = split_exported_pdu(&packet.data);
                writeln!(
                    summary,
                    "packet interface={} timestamp={:?} flags={flags:?} dissector={dissector:?} data={:?}",
                    packet.interface_id,
                    packet.timestamp,
                    String::from_utf8_lossy(data),
                )
                .unwrap();
            }
            block => panic!("unexpected block: {block:?}"),
        }
    }

    summary
}

#[test]
fn finished_recording_contains_section_interfaces_and_packets() {
    let mut writer = assert_ok!(Writer::new(Vec::new(), "Updraft 1.2.3"));
    let flarm = assert_ok!(writer.add_interface(r#"{"transport":"tcp","position":0}"#));
    let gps = assert_ok!(writer.add_interface(r#"{"transport":"internal","sensor":"gps"}"#));

    let start = Duration::from_secs(1_765_288_800);
    let sentence = b"$PFLAU,0,1,1,1,0,,0,,*63\r\n$GPR";
    assert_ok!(writer.write_packet(flarm, start, Dissector::Nmea0183Stream, sentence));
    let fix = br#"{"latitudeDegrees":47.5}"#;
    let at = start + Duration::from_nanos(1_234_567_891);
    assert_ok!(writer.write_packet(gps, at, Dissector::Json, fix));
    let at = start + Duration::from_millis(2_000);
    assert_ok!(writer.write_packet(flarm, at, Dissector::Nmea0183Stream, b"MC"));

    let compressed = assert_ok!(writer.finish());

    insta::assert_snapshot!(summarize(&decompress(&compressed)), @r#"
    section user_application="Updraft 1.2.3"
    interface linktype=WIRESHARK_UPPER_PDU snaplen=0 description=["{\"transport\":\"tcp\",\"position\":0}"]
    interface linktype=WIRESHARK_UPPER_PDU snaplen=0 description=["{\"transport\":\"internal\",\"sensor\":\"gps\"}"]
    packet interface=0 timestamp=1765288800s flags=[1] dissector="nmea0183_stream\0" data="$PFLAU,0,1,1,1,0,,0,,*63\r\n$GPR"
    packet interface=1 timestamp=1765288801.234567s flags=[1] dissector="json" data="{\"latitudeDegrees\":47.5}"
    packet interface=0 timestamp=1765288802s flags=[1] dissector="nmea0183_stream\0" data="MC"
    "#);
}

#[test]
fn cut_recording_contains_packets_up_to_last_flush() {
    let buffer = SharedBuffer::default();
    let mut writer = assert_ok!(Writer::new(buffer.clone(), "Updraft"));
    let device = assert_ok!(writer.add_interface("device"));
    let start = Duration::from_secs(1_765_288_800);

    assert_ok!(writer.write_packet(device, start, Dissector::Nmea0183Stream, b"flushed"));
    assert_ok!(writer.flush());
    let cut = buffer.bytes();

    let at = start + Duration::from_secs(1);
    assert_ok!(writer.write_packet(device, at, Dissector::Nmea0183Stream, b"lost"));
    assert_ok!(writer.flush());
    assert_some_eq!(buffer.bytes().get(..cut.len()), cut.as_slice());

    insta::assert_snapshot!(summarize(&decompress_cut(&cut)), @r#"
    section user_application="Updraft"
    interface linktype=WIRESHARK_UPPER_PDU snaplen=0 description=["device"]
    packet interface=0 timestamp=1765288800s flags=[1] dissector="nmea0183_stream\0" data="flushed"
    "#);
}
