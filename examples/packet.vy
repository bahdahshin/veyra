// A two-byte packet stays a value across construction and access.
fn packet(payload: u8) -> [u8; 2] { [1u8, payload] }
fn read_or_zero(bytes: [u8; 2], i: u32) -> u8 {
    if i < 2u32 { get(bytes, i) } else { 0u8 }
}
proof round_trip(x: u8) {
    let bytes = packet(x);
    read_or_zero(bytes, 1u32) == x && read_or_zero(bytes, 2u32) == 0u8
}
fn main() -> u32 {
    let bytes = packet(99u8);
    if read_or_zero(bytes, 1u32) == 99u8 { 99u32 } else { 0u32 }
}
