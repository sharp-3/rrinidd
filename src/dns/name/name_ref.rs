use std::fmt;

use crate::dns::name::Name;
use crate::dns::name::labels::{Labels, Step, fmt_labels, step};
use crate::dns::wire::{FromWire, ToWire};
use crate::dns::{DnsError, Reader, Writer};

/// パケット中の検査済みのドメイン名
#[derive(Clone, Copy)]
pub struct NameRef<'a> {
    packet: &'a [u8],
    offset: usize,
}

impl<'a> NameRef<'a> {
    pub fn labels(&self) -> Labels<'a> {
        Labels::new(self.packet, self.offset)
    }
}

impl Name {
    pub fn as_name_ref(&self) -> NameRef<'_> {
        NameRef {
            packet: self.as_bytes(),
            offset: 0,
        }
    }
}

impl<'a> FromWire<'a> for NameRef<'a> {
    fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError> {
        let packet = reader.packet();
        let start = reader.offset();
        let mut pos = start;
        let mut len = 1;
        let mut in_place_end = None;
        let end = loop {
            match step(packet, pos)? {
                Step::Label(label, next) => {
                    len += 1 + label.len();
                    if len > Name::MAX_LEN {
                        return Err(DnsError::NameTooLong);
                    }
                    if in_place_end.is_none() {
                        reader.mark_label(pos);
                    }
                    pos = next;
                }
                Step::Pointer(target) => {
                    if target >= start || !reader.is_label(target) {
                        return Err(DnsError::InvalidPointer(target));
                    }
                    in_place_end.get_or_insert(pos + 2);
                    pos = target;
                }
                Step::End => break in_place_end.unwrap_or(pos + 1),
            }
        };
        reader.read_bytes(end - start)?;
        Ok(Self {
            packet,
            offset: start,
        })
    }
}

impl ToWire for NameRef<'_> {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
        writer.write_name(self, false)
    }
}

impl fmt::Display for NameRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_labels(self.labels(), f)
    }
}

impl fmt::Debug for NameRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NameRef(\"{self}\")")
    }
}
