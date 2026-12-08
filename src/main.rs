mod dns;

use dns::{DnsError, Name, Writer};

fn main() -> Result<(), DnsError> {
    let name = Name::from_bytes(b"\x03www\x07Example\x03com\x00")?;
    println!("{name:?}: len={} labels={}", name.len(), name.label_count());
    for label in name.labels() {
        println!("  {label:?}");
    }

    let root = Name::from_bytes(b"\x00")?;
    println!("{root:?}: is_root={}", root.is_root());

    let inputs: [&[u8]; 4] = [b"\x03www", b"\x03www\x00\x00", b"\xc0\x0c", b"\x40"];
    for bytes in inputs {
        println!("{}: {:?}", hex(bytes), Name::from_bytes(bytes));
    }

    let lower = Name::from_bytes(b"\x03www\x07example\x03com\x00")?;
    println!("{name} == {lower}: {}", name == lower);
    println!("eq_ignore_ascii_case: {}", name.eq_ignore_ascii_case(lower));

    let mut writer = Writer::new();
    writer.write(name)?;
    println!("written: {}", hex(&writer.into_bytes()));
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
