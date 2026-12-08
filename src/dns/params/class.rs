use std::fmt;

use crate::dns::wire::{FromWire, ToWire};
use crate::dns::{DnsError, Reader, Writer};

/// DNS CLASS / QCLASS
///
/// <https://www.iana.org/assignments/dns-parameters/dns-parameters.xhtml#dns-parameters-2>
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Class(u16);

impl Class {
    pub const IN: Self = Self(1);
    pub const CH: Self = Self(3);
    pub const HS: Self = Self(4);
    pub const NONE: Self = Self(254);
    pub const ANY: Self = Self(255);

    pub fn name(self) -> Option<&'static str> {
        Some(match self {
            Self::IN => "IN",
            Self::CH => "CH",
            Self::HS => "HS",
            Self::NONE => "NONE",
            Self::ANY => "ANY",
            _ => return None,
        })
    }
}

impl From<u16> for Class {
    fn from(v: u16) -> Self {
        Self(v)
    }
}

impl From<Class> for u16 {
    fn from(v: Class) -> Self {
        v.0
    }
}

impl<'a> FromWire<'a> for Class {
    fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError> {
        Ok(Self(reader.read()?))
    }
}

impl ToWire for Class {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
        writer.write(&self.0)
    }
}

impl fmt::Display for Class {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.name() {
            Some(name) => f.write_str(name),
            None => write!(f, "CLASS{}", self.0),
        }
    }
}

impl fmt::Debug for Class {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Class({self})")
    }
}
