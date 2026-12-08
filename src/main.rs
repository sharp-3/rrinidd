mod dns;

use dns::{DnsError, Header, NameBuf, NameRef, Reader};

#[rustfmt::skip]
const PACKET: [u8; 42] = [
    0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, // header
    3, b'w', b'w', b'w', 7, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0,
    0x00, 0x01, 0x00, 0x01, // qtype, qclass
    0xc0, 0x0c, // -> www.example.com.
    4, b'm', b'a', b'i', b'l', 0xc0, 0x10, // mail -> example.com.
];
const QUESTION_END: usize = 33;

fn main() -> Result<(), DnsError> {
    let mut reader = Reader::new(&PACKET);
    let header: Header = reader.read()?;
    let qname: NameRef = reader.read()?;
    let qtype: u16 = reader.read()?;
    let qclass: u16 = reader.read()?;
    println!(
        "id={:#06x} question: {qname} type={qtype} class={qclass}",
        header.id
    );

    let answer1: NameRef = reader.read()?;
    let answer2: NameRef = reader.read()?;
    println!("c0 0c          -> {answer1:?}");
    println!("4 mail c0 10   -> {answer2:?}");
    println!("labels: {:?}", answer2.labels().collect::<Vec<_>>());
    println!("offset after answers: {}", reader.offset());

    let upper: NameBuf = "WWW.EXAMPLE.COM.".parse()?;
    println!(
        "eq_ignore_ascii_case({upper}): {}",
        answer1.eq_ignore_ascii_case(&upper)
    );

    let owned = answer2.to_name_buf();
    println!("to_name_buf: {owned:?} bytes={}", hex(owned.as_bytes()));

    let mut reader = after_question(&PACKET)?;
    let owned: NameBuf = reader.read()?;
    println!("read::<NameBuf>: {owned:?}");

    let mut skipped = Reader::new(&PACKET);
    skipped.read_bytes(QUESTION_END)?;
    println!("question skipped: {:?}", skipped.read::<NameRef>());

    let cases: [(&str, [u8; 2]); 4] = [
        ("into middle of label", [0xc0, 0x0d]),
        ("into header", [0xc0, 0x02]),
        ("forward", [0xc0, 0x30]),
        ("itself", [0xc0, QUESTION_END as u8]),
    ];
    for (desc, tail) in cases {
        let mut packet = PACKET[..QUESTION_END].to_vec();
        packet.extend_from_slice(&tail);
        let mut reader = after_question(&packet)?;
        println!("{desc}: {:?}", reader.read::<NameRef>());
    }
    Ok(())
}

fn after_question(packet: &[u8]) -> Result<Reader<'_>, DnsError> {
    let mut reader = Reader::new(packet);
    reader.read::<Header>()?;
    reader.read::<NameRef>()?;
    reader.read_bytes(4)?;
    Ok(reader)
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
