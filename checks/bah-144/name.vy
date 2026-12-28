fn double(x: u32) -> u32 { x + x }
proof doubles(x: u8) { double(if x == 0u8 { 0 } else { 21 }) == if x == 0u8 { 0 } else { 42 } }
fn main() -> u32 { double(21) }
