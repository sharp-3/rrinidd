mod label_offsets;
mod reader;
pub use reader::Reader;
mod writer;
pub use writer::Writer;

use crate::dns::DnsError;

pub trait FromWire<'a>: Sized {
    fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError>;
}

pub trait ToWire {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError>;
}

macro_rules! impl_wire_int {
    ($($t:ty),*) => {$(
        impl<'a> FromWire<'a> for $t {
            fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError> {
                let bytes = reader.read_bytes(size_of::<$t>())?;
                Ok(<$t>::from_be_bytes(bytes.try_into().unwrap()))
            }
        }

        impl ToWire for $t {
            fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
                writer.write_bytes(&self.to_be_bytes())
            }
        }
    )*};
}
impl_wire_int!(u8, u16, u32);

impl<'a, const N: usize> FromWire<'a> for [u8; N] {
    fn from_wire(reader: &mut Reader<'a>) -> Result<Self, DnsError> {
        Ok(reader.read_bytes(N)?.try_into().unwrap())
    }
}

impl<const N: usize> ToWire for [u8; N] {
    fn to_wire(&self, writer: &mut Writer) -> Result<(), DnsError> {
        writer.write_bytes(self)
    }
}
