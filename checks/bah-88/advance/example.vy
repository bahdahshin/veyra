fn quotient(x: u8, d: u8) -> u8 { if d == 0u8 { 0u8 } else { x / d } }
fn remainder(x: u8, d: u8) -> u8 { x - quotient(x, d) * d }

proof divides(x: u8, d: u8) {
    let q = quotient(x, d);
    let r = remainder(x, d);
    if d == 0u8 {
        q == 0u8 && r == x
    } else {
        q == x / d && r < d && r == x % d && q * d + r == x
    }
}

fn main() -> u32 {
    if quotient(127u8, 3u8) == 42u8 { 42 } else { 0 }
}
