use crate::dns::DnsError::{self, UnexpectedEof};
use crate::dns::wire::FromWire;
use crate::dns::wire::label_offsets::LabelOffsets;

pub struct Reader<'a> {
    packet: &'a [u8],
    offset: usize,
    labels: LabelOffsets,
}

impl<'a> Reader<'a> {
    pub fn new(packet: &'a [u8]) -> Self {
        Self {
            packet,
            offset: 0,
            labels: LabelOffsets::new(),
        }
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn packet(&self) -> &'a [u8] {
        self.packet
    }

    pub(crate) fn mark_label(&mut self, offset: usize) {
        self.labels.insert(offset);
    }

    pub(crate) fn is_label(&self, offset: usize) -> bool {
        self.labels.contains(offset)
    }

    pub fn peek_bytes(&self, len: usize) -> Result<&'a [u8], DnsError> {
        let end = self.offset.checked_add(len).ok_or(UnexpectedEof)?;
        self.packet.get(self.offset..end).ok_or(UnexpectedEof)
    }

    pub fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], DnsError> {
        let bytes = self.peek_bytes(len)?;
        self.offset += len;
        Ok(bytes)
    }

    pub fn read<T: FromWire<'a>>(&mut self) -> Result<T, DnsError> {
        T::from_wire(self)
    }
}
