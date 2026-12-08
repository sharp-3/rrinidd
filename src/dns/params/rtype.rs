use std::fmt;

use crate::dns::wire::{FromWire, ToWire};
use crate::dns::{DnsError, Reader, Writer};

/// DNS RR TYPE / QTYPE
///
/// <https://www.iana.org/assignments/dns-parameters/dns-parameters.xhtml#dns-parameters-4>
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rtype(u16);

impl Rtype {
    pub const A: Self = Self(1);
    pub const NS: Self = Self(2);
    pub const CNAME: Self = Self(5);
    pub const SOA: Self = Self(6);
    pub const PTR: Self = Self(12);
    pub const MX: Self = Self(15);
    pub const TXT: Self = Self(16);
    pub const AAAA: Self = Self(28);
    pub const SRV: Self = Self(33);
    pub const OPT: Self = Self(41);
    pub const AXFR: Self = Self(252);
    pub const ANY: Self = Self(255);

    pub fn name(self) -> Option<&'static str> {
        Some(match self {
            Self::A => "A",
            Self::NS => "NS",
            Self::CNAME => "CNAME",
            Self::SOA => "SOA",
            Self::PTR => "PTR",
            Self::MX => "MX",
            Self::TXT => "TXT",
            Self::AAAA => "AAAA",
            Self::SRV => "SRV",
            Self::OPT => "OPT",
            Self::AXFR => "AXFR",
            Self::ANY => "ANY",
            _ => return None,
        })
    }
}

impl From<u16> for Rtype {
    fn from(v: u16) -> Self {
        Self(v)
    }
}

impl From<Rtype> for u16 {
    fn from(v: Rtype) -> Self {
        v.0
    }
}

impl<'a> FromWire<'a> for Rtype {
    fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError> {
        Ok(Self(reader.read()?))
    }
}

impl ToWire for Rtype {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
        writer.write(&self.0)
    }
}

impl fmt::Display for Rtype {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.name() {
            Some(name) => f.write_str(name),
            None => write!(f, "TYPE{}", self.0),
        }
    }
}

impl fmt::Debug for Rtype {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rtype({self})")
    }
}
