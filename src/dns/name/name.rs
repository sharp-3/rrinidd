use std::fmt;

use crate::dns::DnsError;
use crate::dns::Writer;
use crate::dns::name::labels::{Labels, Step, fmt_labels, step};
use crate::dns::wire::ToWire;

/// 圧縮されていないワイヤ形式のドメイン名
#[derive(PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Name([u8]);

impl Name {
    pub const MAX_LEN: usize = 255;

    pub fn from_bytes(bytes: &[u8]) -> Result<&Name, DnsError> {
        if bytes.len() > Self::MAX_LEN {
            return Err(DnsError::NameTooLong);
        }
        let mut pos = 0;
        loop {
            match step(bytes, pos)? {
                Step::Label(_, next) => pos = next,
                Step::Pointer(target) => return Err(DnsError::InvalidPointer(target)),
                Step::End => break,
            }
        }
        if pos + 1 != bytes.len() {
            return Err(DnsError::TrailingData);
        }
        Ok(Self::from_bytes_unchecked(bytes))
    }

    pub(super) fn from_bytes_unchecked(bytes: &[u8]) -> &Name {
        // SAFETY: Name は #[repr(transparent)] で [u8] と同じ表現
        unsafe { &*(bytes as *const [u8] as *const Name) }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_root(&self) -> bool {
        self.0 == [0]
    }

    pub fn labels(&self) -> Labels<'_> {
        Labels::new(&self.0, 0)
    }

    pub fn label_count(&self) -> usize {
        self.labels().count()
    }

    pub fn eq_ignore_ascii_case(&self, other: &Name) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl ToWire for Name {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
        writer.write_name(&self, false)
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt_labels(self.labels(), f)
    }
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Name(\"{self}\")")
    }
}
