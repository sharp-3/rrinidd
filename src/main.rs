mod dns;

use dns::Label;

fn main() {
    let inputs: [&[u8]; 6] = [
        b"www",
        b"a.b",
        b"back\\slash",
        b"\x00\xff ",
        b"",
        &[b'a'; 64],
    ];
    for bytes in inputs {
        match Label::from_bytes(bytes) {
            Ok(label) => println!("{label:?}: display={label} len={}", label.len()),
            Err(e) => println!("{} bytes: {e}", bytes.len()),
        }
    }

    let upper = Label::from_bytes(b"Example").unwrap();
    let lower = Label::from_bytes(b"example").unwrap();
    println!("{upper} == {lower}: {}", upper == lower);
    println!(
        "{upper}.eq_ignore_ascii_case({lower}): {}",
        upper.eq_ignore_ascii_case(lower)
    );
}
