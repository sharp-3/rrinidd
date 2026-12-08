use std::fmt;

use crate::dns::wire::{FromWire, ToWire};
use crate::dns::{Class, DnsError, DomainName, NameBuf, Reader, Rtype, Writer};

/// Question セクションのエントリ
#[derive(Debug, Clone, Copy)]
pub struct Question<N: DomainName> {
    pub qname: N,
    pub qtype: Rtype,
    pub qclass: Class,
}

impl<N: DomainName> Question<N> {
    pub fn to_buf(&self) -> Question<NameBuf> {
        Question {
            qname: self.qname.to_name_buf(),
            qtype: self.qtype,
            qclass: self.qclass,
        }
    }
}

impl<'a, N: DomainName + FromWire<'a>> FromWire<'a> for Question<N> {
    fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError> {
        Ok(Self {
            qname: reader.read()?,
            qtype: reader.read()?,
            qclass: reader.read()?,
        })
    }
}

impl<N: DomainName> ToWire for Question<N> {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
        writer.write_name(&self.qname, true)?;
        writer.write(&self.qtype)?;
        writer.write(&self.qclass)
    }
}

impl<N: DomainName> fmt::Display for Question<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.qname, self.qclass, self.qtype)
    }
}
