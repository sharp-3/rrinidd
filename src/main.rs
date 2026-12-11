mod dns;

use std::collections::HashSet;
use std::net::UdpSocket;

use dns::{DnsError, Header, IgnoreAsciiCase, NameBuf, NameRef, Question, Reader};

const LISTEN_ADDR: &str = "127.0.0.1:5300";
const KNOWN_NAMES: [&str; 2] = ["example.com.", "www.example.com."];

fn main() -> std::io::Result<()> {
    let names: Vec<NameBuf> = KNOWN_NAMES
        .iter()
        .map(|s| s.parse().expect("valid name"))
        .collect();
    let known: HashSet<IgnoreAsciiCase<NameRef>> = names
        .iter()
        .map(|name| IgnoreAsciiCase(name.as_name_ref()))
        .collect();

    let socket = UdpSocket::bind(LISTEN_ADDR)?;
    println!("listening on udp://{LISTEN_ADDR}");

    let mut buf = [0u8; 65535];
    loop {
        let (len, src) = match socket.recv_from(&mut buf) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("recv error: {e}");
                continue;
            }
        };
        let packet = &buf[..len];

        println!("{src}: {len} bytes");
        if let Err(e) = dump(&mut Reader::new(packet), &known) {
            println!("  {e}");
        }
        println!("  {}", hex(packet));
    }
}

fn dump<'a>(
    reader: &mut Reader<'a>,
    known: &HashSet<IgnoreAsciiCase<NameRef<'a>>>,
) -> Result<(), DnsError> {
    let header: Header = reader.read()?;
    println!("  {header:?}");
    for _ in 0..header.qdcount {
        let question: Question<NameRef> = reader.read()?;
        let is_known = known.contains(&IgnoreAsciiCase(question.qname));
        println!("  question: {question} known={is_known}");
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
