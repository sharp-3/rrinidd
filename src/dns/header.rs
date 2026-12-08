use crate::dns::wire::{FromWire, ToWire};
use crate::dns::{DnsError, Opcode, Rcode, Reader, Writer};

/// DNS メッセージヘッダ (RFC 1035 4.1.1, RFC 4035 3.2)
///
/// ```text
///                                 1  1  1  1  1  1
///   0  1  2  3  4  5  6  7  8  9  0  1  2  3  4  5
/// +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
/// |                      ID                       |
/// +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
/// |QR|   Opcode  |AA|TC|RD|RA| Z|AD|CD|   RCODE   |
/// +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
/// |                    QDCOUNT                    |
/// |                    ANCOUNT                    |
/// |                    NSCOUNT                    |
/// |                    ARCOUNT                    |
/// +--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
/// ```
///
/// Z ビットは予約領域のため保持せず、書き込み時は常に 0 とする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub id: u16,
    pub qr: bool,
    pub opcode: Opcode,
    pub aa: bool,
    pub tc: bool,
    pub rd: bool,
    pub ra: bool,
    pub ad: bool,
    pub cd: bool,
    pub rcode: Rcode,
    pub qdcount: u16,
    pub ancount: u16,
    pub nscount: u16,
    pub arcount: u16,
}

const QR: u16 = 1 << 15;
const OPCODE_SHIFT: u16 = 11;
const AA: u16 = 1 << 10;
const TC: u16 = 1 << 9;
const RD: u16 = 1 << 8;
const RA: u16 = 1 << 7;
const AD: u16 = 1 << 5;
const CD: u16 = 1 << 4;
const NIBBLE: u16 = 0x0f;

impl Header {
    pub const LEN: usize = 12;

    fn flags(&self) -> u16 {
        let bit = |set: bool, mask: u16| if set { mask } else { 0 };
        bit(self.qr, QR)
            | (u8::from(self.opcode) as u16) << OPCODE_SHIFT
            | bit(self.aa, AA)
            | bit(self.tc, TC)
            | bit(self.rd, RD)
            | bit(self.ra, RA)
            | bit(self.ad, AD)
            | bit(self.cd, CD)
            | u8::from(self.rcode) as u16
    }
}

impl<'a> FromWire<'a> for Header {
    fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError> {
        let id = reader.read()?;
        let flags: u16 = reader.read()?;
        Ok(Self {
            id,
            qr: flags & QR != 0,
            opcode: Opcode::try_from((flags >> OPCODE_SHIFT & NIBBLE) as u8)?,
            aa: flags & AA != 0,
            tc: flags & TC != 0,
            rd: flags & RD != 0,
            ra: flags & RA != 0,
            ad: flags & AD != 0,
            cd: flags & CD != 0,
            rcode: Rcode::try_from((flags & NIBBLE) as u8)?,
            qdcount: reader.read()?,
            ancount: reader.read()?,
            nscount: reader.read()?,
            arcount: reader.read()?,
        })
    }
}

impl ToWire for Header {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
        writer.write(&self.id)?;
        writer.write(&self.flags())?;
        writer.write(&self.qdcount)?;
        writer.write(&self.ancount)?;
        writer.write(&self.nscount)?;
        writer.write(&self.arcount)
    }
}
