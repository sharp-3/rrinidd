use std::fmt;

use crate::dns::name::labels::{Labels, Step, fmt_labels, step};
use crate::dns::name::{Name, NameBuf};
use crate::dns::wire::FromWire;
use crate::dns::{DnsError, Reader};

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

    pub fn to_name_buf(&self) -> NameBuf {
        let mut bytes = Vec::new();
        for label in self.labels() {
            bytes.push(label.len() as u8);
            bytes.extend_from_slice(label.as_bytes());
        }
        bytes.push(0);
        NameBuf::from_vec_unchecked(bytes)
    }

    pub fn eq_ignore_ascii_case(&self, other: &Name) -> bool {
        self.labels().eq_ignore_ascii_case(other.labels())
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
