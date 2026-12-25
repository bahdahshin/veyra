// Choose the fallback before evaluating any partial operation.
fn quotient_or(n: u8, d: u8, fallback: u8) -> u8 {
    if d == 0u8 { fallback } else { n / d }
}
proof quotient_contract(d: u8) {
    let q = quotient_or(42u8, d, 255u8);
    if d == 0u8 { q == 255u8 } else { q * d + 42u8 % d == 42u8 }
}
fn main() -> u32 {
    if quotient_or(42u8, 0u8, 255u8) == 255u8 { 1u32 } else { 0u32 }
}
