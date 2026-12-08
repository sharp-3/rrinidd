use crate::dns::wire::ToWire;
use crate::dns::wire::label_offsets::LabelOffsets;
use crate::dns::{DnsError, Labels, Name};

pub struct Writer {
    packet: Vec<u8>,
    offset: usize,
    labels: LabelOffsets,
}

impl Writer {
    pub fn new() -> Self {
        Self {
            packet: Vec::new(),
            offset: 0,
            labels: LabelOffsets::new(),
        }
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.packet
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), DnsError> {
        self.packet.extend_from_slice(bytes);
        self.offset += bytes.len();
        Ok(())
    }

    pub fn write<T: ToWire + ?Sized>(&mut self, value: &T) -> Result<(), DnsError> {
        value.to_wire(self)
    }

    pub fn write_name(&mut self, name: &Name, compress: bool) -> Result<(), DnsError> {
        let bytes = name.as_bytes();
        let start = self.packet.len();
        let mut pos = 0;
        for label in name.labels() {
            if compress && let Some(target) = self.find_name(bytes, pos, start) {
                return self.write(&(0xc000 | target as u16));
            }
            self.labels.insert(self.packet.len());
            self.write_bytes(&bytes[pos..pos + 1 + label.len()])?;
            pos += 1 + label.len();
        }
        self.write_bytes(&[0])
    }

    fn find_name(&self, name: &[u8], pos: usize, before: usize) -> Option<usize> {
        self.labels
            .iter()
            .take_while(|&offset| offset < before)
            .find(|&offset| {
                Labels::new(&self.packet, offset).eq_ignore_ascii_case(Labels::new(name, pos))
            })
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.packet
    }
}
