// Veyra 0.0.2. Pure functions with value arguments and explicit widths.
fn low_nibble(x: u8) -> u8 { x % 16u8 }
fn high_nibble(x: u8) -> u8 { x / 16u8 }
fn join_nibbles(hi: u8, lo: u8) -> u8 {
    low_nibble(hi) * 16u8 + low_nibble(lo)
}
fn ascii_upper(x: u8) -> u8 {
    if x >= 97u8 && x <= 122u8 { x - 32u8 } else { x }
}
fn map_pair(f: fn(u8)->u8, pair: [u8; 2]) -> [u8; 2] {
    [f(get(pair, 0u32)), f(get(pair, 1u32))]
}
fn pair_at_or(pair: [u8; 2], index: u32, fallback: u8) -> u8 {
    if index < 2u32 { get(pair, index) } else { fallback }
}
// Result bytes are [success flag, quotient]. The failure payload is zero.
fn divide_byte(x: u8, y: u8) -> [u8; 2] {
    if y == 0u8 { [0u8, 0u8] } else { [1u8, x / y] }
}
proof nibble_round_trip(x: u8) {
    join_nibbles(high_nibble(x), low_nibble(x)) == x
}
proof uppercase_stable(x: u8) { ascii_upper(ascii_upper(x)) == ascii_upper(x) }
proof quotient_contract(x: u8, y: u8) {
    let result = divide_byte(x, y);
    let tag = get(result, 0u32);
    let q = get(result, 1u32);
    if y == 0u8 { tag == 0u8 && q == 0u8 } else { tag == 1u8 && q == x / y }
}
