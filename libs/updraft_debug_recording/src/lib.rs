//! Writes and reads debug recordings, which are gzip-compressed pcapng files.
//!
//! A debug recording is one gzip member with one pcapng section. Each packet
//! uses the Wireshark Upper PDU link type, so that Wireshark selects the
//! dissector by name. See ADR 0010 for the reasons.

use std::borrow::Cow;
use std::io::{self, Write};
use std::time::Duration;

use flate2::Compression;
use flate2::write::GzEncoder;
use pcap_file::DataLink;
pub use pcap_file::pcapng::PcapNgWriteError;
use pcap_file::pcapng::blocks::enhanced_packet::{EnhancedPacketBlock, EnhancedPacketOption};
use pcap_file::pcapng::blocks::interface_description::{
    InterfaceDescriptionBlock, InterfaceDescriptionOption,
};
use pcap_file::pcapng::blocks::section_header::{SectionHeaderBlock, SectionHeaderOption};
use pcap_file::pcapng::{PcapNgBlock, PcapNgWriter};

mod reader;
#[cfg(test)]
mod tests;

pub use reader::{Packet, ReadError, Reader, is_debug_recording};

/// The exported PDU tag that names the dissector of the packet data.
const EXPORTED_PDU_DISSECTOR_NAME: u16 = 12;
/// The exported PDU tag that ends the tag list.
const EXPORTED_PDU_END: u16 = 0;
/// The `epb_flags` value for a packet that Updraft received.
const INBOUND: u32 = 0b01;

/// A pcapng interface in a debug recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct InterfaceId(u32);

/// The Wireshark dissector that decodes the data of a packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dissector {
    /// NMEA 0183 data as a byte stream, decoded by the
    /// [NMEA plugin](https://github.com/Turbo87/wireshark-nmea-stream).
    Nmea0183Stream,
    /// One JSON document.
    Json,
}

impl Dissector {
    fn name(self) -> &'static str {
        match self {
            Self::Nmea0183Stream => "nmea0183_stream",
            Self::Json => "json",
        }
    }

    fn from_name(name: &[u8]) -> Option<Self> {
        let mut dissectors = [Self::Nmea0183Stream, Self::Json].into_iter();
        dissectors.find(|dissector| dissector.name().as_bytes() == name)
    }
}

/// Writes one debug recording.
///
/// A pcapng block is written completely or not at all, and
/// [`Writer::flush()`] flushes only between blocks. A file that is cut after a
/// flush therefore contains complete blocks, but no gzip trailer.
pub struct Writer<W: Write> {
    pcapng: PcapNgWriter<GzEncoder<W>>,
    interface_count: u32,
}

impl<W: Write> Writer<W> {
    /// Starts a debug recording with a section header.
    ///
    /// `user_application` names the application that wrote the file, for
    /// example `Updraft 1.2.3`.
    ///
    /// # Errors
    ///
    /// Returns [`PcapNgWriteError::Io`] if `writer` fails.
    pub fn new(writer: W, user_application: &str) -> Result<Self, PcapNgWriteError> {
        let encoder = GzEncoder::new(writer, Compression::default());
        let section = SectionHeaderBlock {
            options: vec![SectionHeaderOption::UserApplication(Cow::Borrowed(
                user_application,
            ))],
            ..Default::default()
        };
        let pcapng = PcapNgWriter::with_section_header(encoder, section)?;
        Ok(Self {
            pcapng,
            interface_count: 0,
        })
    }

    /// Adds an interface for one data source.
    ///
    /// The interface uses the Upper PDU link type and microsecond timestamps.
    /// `description` becomes the `if_description` option.
    ///
    /// # Errors
    ///
    /// Returns [`PcapNgWriteError::Io`] if the underlying writer fails.
    pub fn add_interface(&mut self, description: &str) -> Result<InterfaceId, PcapNgWriteError> {
        let interface = InterfaceDescriptionBlock {
            linktype: DataLink::WIRESHARK_UPPER_PDU,
            snaplen: 0,
            options: vec![InterfaceDescriptionOption::IfDescription(Cow::Borrowed(
                description,
            ))],
        };
        self.pcapng.write_block(&interface.into_block())?;

        let id = InterfaceId(self.interface_count);
        self.interface_count += 1;
        Ok(id)
    }

    /// Writes data that Updraft received as one inbound packet.
    ///
    /// `timestamp` is the receive time since the Unix epoch in UTC. The file
    /// keeps it to the microsecond and drops the rest.
    ///
    /// # Errors
    ///
    /// - [`PcapNgWriteError::Io`] if the underlying writer fails.
    /// - [`PcapNgWriteError::Validation`] if `interface` belongs to a different
    ///   writer, or if `timestamp` doesn't fit into 64 bits of microseconds.
    pub fn write_packet(
        &mut self,
        interface: InterfaceId,
        timestamp: Duration,
        dissector: Dissector,
        data: &[u8],
    ) -> Result<(), PcapNgWriteError> {
        let payload = exported_pdu(dissector, data);
        let packet = EnhancedPacketBlock {
            interface_id: interface.0,
            timestamp,
            original_len: payload.len() as u32,
            data: Cow::Owned(payload),
            options: vec![EnhancedPacketOption::Flags(INBOUND)],
        };
        self.pcapng.write_block(&packet.into_block())?;
        Ok(())
    }

    /// Writes the compressed data of all complete blocks to the underlying
    /// writer.
    ///
    /// The flush doesn't call `fsync`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying writer fails.
    pub fn flush(&mut self) -> io::Result<()> {
        self.pcapng.get_mut().flush()
    }

    /// Writes the gzip trailer and returns the underlying writer.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying writer fails.
    pub fn finish(self) -> io::Result<W> {
        self.pcapng.into_inner().finish()
    }
}

/// Builds an Upper PDU payload that names `dissector` before `data`.
///
/// Each exported PDU tag is a big-endian tag number and length. The dissector
/// name is padded with zero bytes to a multiple of 4 bytes, as Wireshark
/// writes it.
fn exported_pdu(dissector: Dissector, data: &[u8]) -> Vec<u8> {
    let name = dissector.name().as_bytes();
    let padded_len = name.len().next_multiple_of(4);

    let mut payload = Vec::with_capacity(4 + padded_len + 4 + data.len());
    payload.extend_from_slice(&EXPORTED_PDU_DISSECTOR_NAME.to_be_bytes());
    payload.extend_from_slice(&(padded_len as u16).to_be_bytes());
    payload.extend_from_slice(name);
    payload.resize(4 + padded_len, 0);
    payload.extend_from_slice(&EXPORTED_PDU_END.to_be_bytes());
    payload.extend_from_slice(&0u16.to_be_bytes());
    payload.extend_from_slice(data);
    payload
}
