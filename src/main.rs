mod dns;

use std::net::UdpSocket;

use dns::{Class, DnsError, Header, NameRef, Reader, Rtype};

const LISTEN_ADDR: &str = "127.0.0.1:5300";

fn main() -> std::io::Result<()> {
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
        if let Err(e) = dump(&mut Reader::new(packet)) {
            println!("  {e}");
        }
        println!("  {}", hex(packet));
    }
}

fn dump(reader: &mut Reader<'_>) -> Result<(), DnsError> {
    let header: Header = reader.read()?;
    println!("  {header:?}");
    for _ in 0..header.qdcount {
        let qname: NameRef = reader.read()?;
        let qtype: Rtype = reader.read()?;
        let qclass: Class = reader.read()?;
        println!("  question: {qname} {qclass} {qtype}");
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
