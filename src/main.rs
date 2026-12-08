mod dns;

use dns::{DnsError, Reader, Writer};

fn main() -> Result<(), DnsError> {
    let mut writer = Writer::new();
    writer.write(&0x12u8)?;
    writer.write(&0x3456u16)?;
    writer.write(&0x789a_bcdeu32)?;
    writer.write(&[192u8, 0, 2, 1])?;
    let bytes = writer.into_bytes();
    println!("written: {}", hex(&bytes));

    let mut reader = Reader::new(&bytes);
    println!("u8      = {:#04x}", reader.read::<u8>()?);
    println!("u16     = {:#06x}", reader.read::<u16>()?);
    println!("u32     = {:#010x}", reader.read::<u32>()?);
    println!("[u8; 4] = {:?}", reader.read::<[u8; 4]>()?);
    println!("eof     = {:?}", reader.read::<u8>());
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
