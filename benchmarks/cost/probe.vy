fn increment(x: u8) -> u8 { x + 1u8 }
fn via_pointer(f: fn(u8)->u8, x: u8) -> u8 { f(x) }
fn known(x: u8) -> u8 { via_pointer(increment, x) }
fn byte_at(bytes: [u8; 256], index: u32) -> u8 { get(bytes, index) }
fn copy_block(bytes: [u8; 256]) -> [u8; 256] { bytes }
fn send_twice(f: fn([u8; 256])->u8, bytes: [u8; 256]) -> u8 {
    let a = f(bytes);
    a + f(bytes)
}
proof composition(x: u8) { known(x) == increment(x) }
