mod dns;

use dns::{Opcode, Rcode};

fn main() {
    for v in [0u8, 2, 4, 5, 6, 7, 15, 16] {
        println!("opcode {v:>2}: {:?}", Opcode::try_from(v));
    }
    for v in [0u8, 1, 3, 5, 11, 15, 16] {
        println!("rcode  {v:>2}: {:?}", Rcode::try_from(v));
    }
}
