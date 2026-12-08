mod dns;

use dns::{DnsError, DomainName, Name, NameBuf, NameRef, Reader, Writer};

fn main() -> Result<(), DnsError> {
    let buf: NameBuf = "www.example.com.".parse()?;
    let name: &Name = Name::from_bytes(b"\x04mail\x07EXAMPLE\x03com\x00")?;

    let mut writer = Writer::new();
    writer.write_bytes(&[0; 12])?;
    writer.write_name(&buf, true)?;
    writer.write_name(&name, true)?;
    let packet = writer.into_bytes();
    println!("written: {}", hex(&packet[12..]));

    let mut reader = Reader::new(&packet);
    reader.read_bytes(12)?;
    let www: NameRef = reader.read()?;
    let mail: NameRef = reader.read()?;

    describe("NameBuf", &buf);
    describe("&Name", &name);
    describe("NameRef", &mail);

    println!(
        "NameRef == NameBuf (ignore case): {}",
        www.eq_ignore_ascii_case(&buf)
    );
    println!(
        "NameRef == &Name (ignore case): {}",
        mail.eq_ignore_ascii_case(&name)
    );
    println!(
        "NameRef == NameBuf (ignore case): {}",
        mail.eq_ignore_ascii_case(&buf)
    );

    let mut out = Writer::new();
    out.write_bytes(&[0; 12])?;
    out.write_name(&www, true)?;
    out.write_name(&mail, true)?;
    out.write(&mail)?;
    println!("NameRef rewritten: {}", hex(&out.as_bytes()[12..]));

    let mut repeated = Writer::new();
    repeated.write_bytes(&[0; 12])?;
    repeated.write_name(&"a.a.".parse::<NameBuf>()?, true)?;
    println!("a.a. compressed: {}", hex(&repeated.as_bytes()[12..]));
    Ok(())
}

fn describe(kind: &str, name: &impl DomainName) {
    println!(
        "{kind:<7} {name}: labels={:?} to_name_buf={:?}",
        name.labels().collect::<Vec<_>>(),
        name.to_name_buf()
    );
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
