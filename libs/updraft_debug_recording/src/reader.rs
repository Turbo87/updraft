use std::io::{BufRead, Read, Take};
use std::time::Duration;

use flate2::bufread::MultiGzDecoder;
use pcap_file::DataLink;
use pcap_file::pcapng::blocks::enhanced_packet::{EnhancedPacketBlock, EnhancedPacketOption};
use pcap_file::pcapng::blocks::interface_description::{
    InterfaceDescriptionBlock, InterfaceDescriptionOption,
};
use pcap_file::pcapng::{Block, PcapNgReadError, PcapNgReader};

use crate::{Dissector, EXPORTED_PDU_DISSECTOR_NAME, EXPORTED_PDU_END, InterfaceId};

const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];
/// The block type of a section header, which is the same in both byte orders.
const PCAPNG_MAGIC: [u8; 4] = [0x0a, 0x0d, 0x0d, 0x0a];

/// The largest decompressed size that a [`Reader`] reads, in bytes.
///
/// A small gzip file can contain data that doesn't fit into the memory of a
/// phone. Ten hours of data from two devices need about 60 MB.
const MAX_SIZE: u64 = 512_000_000;

/// The bits of the `epb_flags` value that contain the direction.
const DIRECTION_MASK: u32 = 0b11;
const OUTBOUND: u32 = 0b10;

/// Checks if a file can be a debug recording, from the first bytes of the file.
///
/// This is also `true` for all other gzip and pcapng files.
pub fn is_debug_recording(start: &[u8]) -> bool {
    start.starts_with(&GZIP_MAGIC) || start.starts_with(&PCAPNG_MAGIC)
}

/// The reason why a [`Reader`] stopped before the end of a file.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    /// The rest of the file can't be read. This is normal for a file that a
    /// crash has cut. A wrong gzip checksum causes this error after the last
    /// packet.
    #[error("the file is damaged or cut")]
    Damaged(#[source] PcapNgReadError),
    /// The decompressed data reached the limit that protects the memory of the
    /// device.
    #[error("the decompressed data is larger than {MAX_SIZE} bytes")]
    TooLarge,
    /// The file has another pcapng section. Updraft writes only one.
    #[error("the file has more than one section")]
    SeveralSections,
}

/// Data that Updraft received in one read from a device or a sensor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packet {
    pub interface: InterfaceId,
    /// The receive time since the Unix epoch in UTC.
    ///
    /// It can be earlier than the time of the packet before.
    pub timestamp: Duration,
    pub dissector: Dissector,
    pub data: Vec<u8>,
}

/// Reads one debug recording, compressed or not.
pub struct Reader<'a> {
    pcapng: PcapNgReader<Take<Box<dyn Read + 'a>>>,
}

impl<'a> Reader<'a> {
    /// Opens a debug recording and reads its section header.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError::Damaged`] if `file` fails, or if it doesn't start
    /// with a pcapng section.
    pub fn new(file: impl BufRead + 'a) -> Result<Self, ReadError> {
        Self::with_max_size(file, MAX_SIZE)
    }

    fn with_max_size(mut file: impl BufRead + 'a, max_size: u64) -> Result<Self, ReadError> {
        let start = file.fill_buf();
        let start = start.map_err(|error| ReadError::Damaged(PcapNgReadError::Io(error)))?;
        let pcapng: Box<dyn Read + 'a> = match start.starts_with(&GZIP_MAGIC) {
            // A second gzip member can contain a second section.
            true => Box::new(MultiGzDecoder::new(file)),
            false => Box::new(file),
        };
        let pcapng = PcapNgReader::new(pcapng.take(max_size)).map_err(ReadError::Damaged)?;
        Ok(Self { pcapng })
    }

    /// Returns the description of an interface from a packet of this reader.
    ///
    /// It is empty when the file has no description for the interface.
    pub fn description(&self, interface: InterfaceId) -> &str {
        let interface = self.pcapng.interfaces().get(interface.0 as usize);
        let mut options = interface.iter().flat_map(|interface| &interface.options);
        let description = options.find_map(|option| match option {
            InterfaceDescriptionOption::IfDescription(text) => Some(text.as_ref()),
            _ => None,
        });
        description.unwrap_or_default()
    }

    /// Returns the next packet that Updraft received, or `None` at the end of
    /// the file.
    ///
    /// Skips outbound packets, and all other data that [`Writer`] doesn't write.
    ///
    /// # Errors
    ///
    /// Returns a [`ReadError`] if the rest of the file can't be read. The
    /// packets before the error are valid. A call after an error can return the
    /// same error or wrong packets.
    ///
    /// [`Writer`]: crate::Writer
    pub fn next_packet(&mut self) -> Result<Option<Packet>, ReadError> {
        let end = loop {
            match self.pcapng.next_block() {
                Some(Ok((Block::SectionHeader(_), _))) => return Err(ReadError::SeveralSections),
                Some(Ok((Block::EnhancedPacket(block), state))) => {
                    let interface = &state.interfaces()[block.interface_id as usize];
                    if let Some(packet) = inbound_packet(&block, interface) {
                        return Ok(Some(packet));
                    }
                }
                Some(Ok(_)) => {}
                Some(Err(error)) => break Err(ReadError::Damaged(error)),
                None => break Ok(None),
            }
        };
        match self.pcapng.get_ref().limit() {
            0 => Err(ReadError::TooLarge),
            _ => end,
        }
    }
}

/// Returns `None` for an outbound packet and for a packet that [`Writer`]
/// doesn't write.
///
/// [`Writer`]: crate::Writer
fn inbound_packet(
    block: &EnhancedPacketBlock<'_>,
    interface: &InterfaceDescriptionBlock<'_>,
) -> Option<Packet> {
    let is_outbound = block.options.iter().any(|option| match option {
        EnhancedPacketOption::Flags(flags) => flags & DIRECTION_MASK == OUTBOUND,
        _ => false,
    });
    if is_outbound || interface.linktype != DataLink::WIRESHARK_UPPER_PDU {
        return None;
    }
    let (dissector, data) = split_exported_pdu(&block.data)?;
    Some(Packet {
        interface: InterfaceId(block.interface_id),
        timestamp: block.timestamp,
        dissector,
        data: data.to_vec(),
    })
}

/// Splits an Upper PDU payload into its dissector and its data.
///
/// Returns `None` if the tags are damaged or name no known dissector.
fn split_exported_pdu(mut payload: &[u8]) -> Option<(Dissector, &[u8])> {
    let mut dissector = None;
    loop {
        let (&[tag_high, tag_low, len_high, len_low], rest) = payload.split_first_chunk()?;
        let len = u16::from_be_bytes([len_high, len_low]);
        let (value, rest) = rest.split_at_checked(usize::from(len))?;
        match u16::from_be_bytes([tag_high, tag_low]) {
            EXPORTED_PDU_END => return Some((dissector?, rest)),
            EXPORTED_PDU_DISSECTOR_NAME => {
                let name = value.split(|byte| *byte == 0).next()?;
                dissector = Dissector::from_name(name);
            }
            _ => {}
        }
        payload = rest;
    }
}

#[cfg(test)]
mod tests;
