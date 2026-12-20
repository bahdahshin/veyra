// A pure library: no hosted main, no printing, no allocation API.
fn increment(x: u8) -> u8 { x + 1u8 }
fn apply(f: fn(u8)->u8, x: u8) -> u8 { f(x) }
fn read_byte(index: u32) -> u8 {
    let bytes = [10u8, 20u8, 30u8, 41u8];
    get(bytes, index)
}
fn divide(a: u32, b: u32) -> u32 { a / b }
fn kernel_value() -> u32 {
    let byte = apply(increment, read_byte(3u32));
    if byte == 42u8 { divide(84u32, 2u32) } else { 0u32 }
}
proof increment_wraps(x: u8) { increment(x) - 1u8 == x }
proof last_byte() { read_byte(3u32) == 41u8 }
