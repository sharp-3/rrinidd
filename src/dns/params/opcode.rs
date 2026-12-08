use std::fmt;

use crate::dns::DnsError;

/// DNS OpCode (4 bit)
///
/// <https://www.iana.org/assignments/dns-parameters/dns-parameters.xhtml#dns-parameters-5>
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Opcode(u8);

impl Opcode {
    pub const QUERY: Self = Self(0);
    pub const IQUERY: Self = Self(1);
    pub const STATUS: Self = Self(2);
    pub const NOTIFY: Self = Self(4);
    pub const UPDATE: Self = Self(5);
    pub const DSO: Self = Self(6);

    pub fn name(self) -> Option<&'static str> {
        Some(match self {
            Self::QUERY => "QUERY",
            Self::IQUERY => "IQUERY",
            Self::STATUS => "STATUS",
            Self::NOTIFY => "NOTIFY",
            Self::UPDATE => "UPDATE",
            Self::DSO => "DSO",
            _ => return None,
        })
    }
}

impl TryFrom<u8> for Opcode {
    type Error = DnsError;

    fn try_from(v: u8) -> Result<Self, Self::Error> {
        if v <= 0x0f {
            Ok(Self(v))
        } else {
            Err(DnsError::InvalidOpcode(v))
        }
    }
}

impl From<Opcode> for u8 {
    fn from(v: Opcode) -> Self {
        v.0
    }
}

impl fmt::Display for Opcode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.name() {
            Some(name) => f.write_str(name),
            None => write!(f, "OPCODE{}", self.0),
        }
    }
}

impl fmt::Debug for Opcode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Opcode({self})")
    }
}
