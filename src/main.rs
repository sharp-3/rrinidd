mod dns;

use dns::{DnsError, Header, NameBuf, NameRef, Opcode, Rcode, Reader, Writer};

fn main() -> Result<(), DnsError> {
    let names: [(&str, bool); 6] = [
        ("www.example.com.", true),
        ("WWW.EXAMPLE.COM.", true),
        ("mail.example.com.", true),
        ("example.org.", true),
        ("ns.example.org.", true),
        ("www.example.com.", false),
    ];

    let mut writer = Writer::new();
    writer.write(&header(names.len() as u16))?;
    for (s, compress) in names {
        let name: NameBuf = s.parse()?;
        let before = writer.offset();
        writer.write_name(&name, compress)?;
        let bytes = &writer.as_bytes()[before..];
        println!(
            "{before:>2}: {s:<18} compress={compress:<5} -> {}",
            hex(bytes)
        );
    }

    let packet = writer.into_bytes();
    println!("total {} bytes", packet.len());

    let mut reader = Reader::new(&packet);
    let header: Header = reader.read()?;
    for _ in 0..header.qdcount {
        let name: NameRef = reader.read()?;
        println!("read back: {name}");
    }
    Ok(())
}

fn header(qdcount: u16) -> Header {
    Header {
        id: 0,
        qr: false,
        opcode: Opcode::QUERY,
        aa: false,
        tc: false,
        rd: false,
        ra: false,
        ad: false,
        cd: false,
        rcode: Rcode::NOERROR,
        qdcount,
        ancount: 0,
        nscount: 0,
        arcount: 0,
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
