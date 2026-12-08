mod dns;

use std::collections::HashMap;

use dns::{DnsError, Label, Name, NameBuf};

fn main() -> Result<(), DnsError> {
    let inputs = [
        "www.example.com.",
        ".",
        "a\\.b.example.",
        "\\065\\066c.",
        "www.example.com",
        "a..b.",
        "\\256.",
        "",
    ];
    for s in inputs {
        println!("{s:?}: {:?}", s.parse::<NameBuf>());
    }

    let mut name = NameBuf::root();
    for label in ["www", "example", "com"] {
        name.push_label(Label::from_bytes(label.as_bytes())?)?;
        println!("push_label({label:?}): {name}");
    }

    let borrowed: &Name = &name;
    println!("deref: {borrowed:?} labels={}", borrowed.label_count());
    println!("to_owned: {:?}", borrowed.to_owned());

    let mut zones = HashMap::new();
    zones.insert("example.com.".parse::<NameBuf>()?, "zone");
    let key = Name::from_bytes(b"\x07example\x03com\x00")?;
    println!("lookup by &Name: {:?}", zones.get(key));

    let long = Label::from_bytes(&[b'a'; 63])?;
    let mut name = NameBuf::root();
    let err = loop {
        if let Err(e) = name.push_label(long) {
            break e;
        }
    };
    println!("push_label until full: len={} {err}", name.len());
    Ok(())
}
