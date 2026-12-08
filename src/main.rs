mod dns;

use std::net::UdpSocket;

use dns::Reader;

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

        let mut reader = Reader::new(packet);
        match reader.read::<u16>() {
            Ok(id) => println!("{src}: {len} bytes, id=0x{id:04x}"),
            Err(e) => println!("{src}: {len} bytes, {e}"),
        }
        println!("  {}", hex(packet));
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
