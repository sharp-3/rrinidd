use std::borrow::Borrow;
use std::fmt;
use std::iter;
use std::ops::Deref;
use std::str::FromStr;

use crate::dns::name::{DomainName, Label, Labels, Name, NameRef};
use crate::dns::wire::{FromWire, ToWire};
use crate::dns::{DnsError, Reader, Writer};

/// 自前で持つドメイン名
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct NameBuf(Vec<u8>);

impl NameBuf {
    pub fn root() -> Self {
        Self(vec![0])
    }

    pub(super) fn from_labels(labels: Labels<'_>) -> Self {
        let mut bytes = Vec::new();
        for label in labels {
            bytes.push(label.len() as u8);
            bytes.extend_from_slice(label.as_bytes());
        }
        bytes.push(0);
        Self(bytes)
    }

    pub fn push_label(&mut self, label: &Label) -> Result<(), DnsError> {
        if self.0.len() + 1 + label.len() > Name::MAX_LEN {
            return Err(DnsError::NameTooLong);
        }
        let root = self.0.len() - 1;
        let len = label.len() as u8;
        self.0.splice(
            root..root,
            iter::once(len).chain(label.as_bytes().iter().copied()),
        );
        Ok(())
    }

    pub fn as_name(&self) -> &Name {
        Name::from_bytes_unchecked(&self.0)
    }
}

impl Deref for NameBuf {
    type Target = Name;

    fn deref(&self) -> &Name {
        self.as_name()
    }
}

impl Borrow<Name> for NameBuf {
    fn borrow(&self) -> &Name {
        self.as_name()
    }
}

impl AsRef<Name> for NameBuf {
    fn as_ref(&self) -> &Name {
        self.as_name()
    }
}

impl From<&Name> for NameBuf {
    fn from(name: &Name) -> Self {
        Self(name.as_bytes().to_vec())
    }
}

impl ToOwned for Name {
    type Owned = NameBuf;

    fn to_owned(&self) -> NameBuf {
        NameBuf::from(self)
    }
}

impl<'a> FromWire<'a> for NameBuf {
    fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError> {
        Ok(reader.read::<NameRef>()?.to_name_buf())
    }
}

impl ToWire for NameBuf {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
        writer.write_name(self, false)
    }
}

impl FromStr for NameBuf {
    type Err = DnsError;

    fn from_str(s: &str) -> Result<Self, DnsError> {
        if s == "." {
            return Ok(Self::root());
        }
        let mut name = Self::root();
        let mut label = Vec::new();
        let mut bytes = s.bytes();
        while let Some(b) = bytes.next() {
            match b {
                b'.' => {
                    name.push_label(Label::from_bytes(&label)?)?;
                    label.clear();
                }
                b'\\' => label.push(unescape(&mut bytes)?),
                _ => label.push(b),
            }
        }
        if s.is_empty() || !label.is_empty() {
            return Err(DnsError::RelativeName);
        }
        Ok(name)
    }
}

fn unescape(bytes: &mut impl Iterator<Item = u8>) -> Result<u8, DnsError> {
    let first = bytes.next().ok_or(DnsError::InvalidEscape)?;
    if !first.is_ascii_digit() {
        return Ok(first);
    }
    let mut value = u16::from(first - b'0');
    for _ in 0..2 {
        let digit = bytes
            .next()
            .filter(u8::is_ascii_digit)
            .ok_or(DnsError::InvalidEscape)?;
        value = value * 10 + u16::from(digit - b'0');
    }
    u8::try_from(value).map_err(|_| DnsError::InvalidEscape)
}

impl fmt::Display for NameBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_name(), f)
    }
}

impl fmt::Debug for NameBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NameBuf(\"{self}\")")
    }
}
