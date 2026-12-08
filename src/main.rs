mod dns;

use dns::{DnsError, Header, Opcode, Rcode, Reader, Writer};

fn main() -> Result<(), DnsError> {
    let header = Header {
        id: 0x3904,
        qr: false,
        opcode: Opcode::QUERY,
        aa: false,
        tc: false,
        rd: true,
        ra: false,
        ad: true,
        cd: false,
        rcode: Rcode::NOERROR,
        qdcount: 1,
        ancount: 0,
        nscount: 0,
        arcount: 0,
    };

    let mut writer = Writer::new();
    writer.write(&header)?;
    let bytes = writer.into_bytes();
    println!("written: {}", hex(&bytes));

    let decoded: Header = Reader::new(&bytes).read()?;
    println!("decoded: {decoded:#?}");
    println!("roundtrip: {}", decoded == header);
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
