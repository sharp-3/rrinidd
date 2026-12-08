use crate::dns::DnsError;
use crate::dns::wire::ToWire;

pub struct Writer {
    packet: Vec<u8>,
    offset: usize,
    labels: [u8; 2047], // (0x3FFF - 0x000C) / u8::BITS
}

impl Writer {
    pub fn new() -> Self {
        Self {
            packet: Vec::new(),
            offset: 0,
            labels: [0; 2047],
        }
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), DnsError> {
        self.packet.extend_from_slice(bytes);
        self.offset += bytes.len();
        Ok(())
    }

    pub fn write<T: ToWire + ?Sized>(&mut self, value: &T) -> Result<(), DnsError> {
        value.to_wire(self)
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.packet
    }
}
