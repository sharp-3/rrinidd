use std::fmt;

use crate::dns::DnsError;

/// 1〜63 バイトのラベル
#[derive(PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Label([u8]);

impl Label {
    pub const MAX_LEN: usize = 63;

    pub fn from_bytes(bytes: &[u8]) -> Result<&Label, DnsError> {
        match bytes.len() {
            0 => Err(DnsError::EmptyLabel),
            len if len > Self::MAX_LEN => Err(DnsError::LabelTooLong(len)),
            _ => Ok(Self::from_bytes_unchecked(bytes)),
        }
    }

    pub(super) fn from_bytes_unchecked(bytes: &[u8]) -> &Label {
        // SAFETY: Label は #[repr(transparent)] で [u8] と同じ表現
        unsafe { &*(bytes as *const [u8] as *const Label) }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn eq_ignore_ascii_case(&self, other: &Label) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for &b in &self.0 {
            match b {
                b'.' | b'\\' => write!(f, "\\{}", b as char)?,
                0x21..=0x7e => write!(f, "{}", b as char)?,
                _ => write!(f, "\\{b:03}")?,
            }
        }
        Ok(())
    }
}

impl fmt::Debug for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Label(\"{self}\")")
    }
}
