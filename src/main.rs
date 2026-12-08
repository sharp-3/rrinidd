mod dns;

use dns::{
    Class, DnsError, Header, Name, NameBuf, NameRef, Opcode, Question, Rcode, Reader, Rtype, Writer,
};

fn main() -> Result<(), DnsError> {
    let www = Question {
        qname: "www.example.com.".parse::<NameBuf>()?,
        qtype: Rtype::A,
        qclass: Class::IN,
    };
    let mx = Question {
        qname: Name::from_bytes(b"\x07EXAMPLE\x03com\x00")?,
        qtype: Rtype::MX,
        qclass: Class::IN,
    };

    let mut writer = Writer::new();
    writer.write(&header(2))?;
    writer.write(&www)?;
    writer.write(&mx)?;
    let packet = writer.into_bytes();
    println!("written: {}", hex(&packet[Header::LEN..]));

    let mut reader = Reader::new(&packet);
    let header: Header = reader.read()?;
    let first: Question<NameRef> = reader.read()?;
    let second: Question<NameBuf> = reader.read()?;
    println!("qdcount={}", header.qdcount);
    println!("Question<NameRef>: {first}");
    println!("Question<NameBuf>: {second}");
    println!("to_buf: {:?}", first.to_buf());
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
