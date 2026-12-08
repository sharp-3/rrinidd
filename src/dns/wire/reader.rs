use crate::dns::DnsError::{self, UnexpectedEof};
use crate::dns::wire::FromWire;

pub struct Reader<'a> {
    packet: &'a [u8],
    offset: usize,
    labels: [u8; 2047], // (0x3FFF - 0x000C) / u8::BITS
}

impl<'a> Reader<'a> {
    pub fn new(packet: &'a [u8]) -> Self {
        Self {
            packet,
            offset: 0,
            labels: [0; 2047],
        }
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
