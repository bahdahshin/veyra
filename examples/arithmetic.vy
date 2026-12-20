fn max_byte(a: u8, b: u8) -> u8 { if a > b { a } else { b } }
proof max_is_upper_bound(a: u8, b: u8) { max_byte(a, b) >= a && max_byte(a, b) >= b }
fn main() -> u32 { 4294967295u32 + 2u32 }
