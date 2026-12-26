// Uppercase ASCII. Keep only the low four bits of the argument.
fn hex_digit(value: u8) -> u8 {
    let nibble = value % 16u8;
    if nibble < 10u8 { 48u8 + nibble } else { 55u8 + nibble }
}
fn hex_byte(value: u8) -> [u8; 2] {
    [hex_digit(value / 16u8), hex_digit(value)]
}
fn unhex_digit(digit: u8) -> u8 {
    if digit <= 57u8 { digit - 48u8 } else { digit - 55u8 }
}
fn hex_ascii(c: u8) -> bool {
    (48u8 <= c && c <= 57u8) || (65u8 <= c && c <= 70u8)
}
proof hex_round_trip(value: u8) {
    let pair = hex_byte(value);
    let hi = get(pair, 0u32);
    let lo = get(pair, 1u32);
    hex_ascii(hi) && hex_ascii(lo) &&
    unhex_digit(hi) * 16u8 + unhex_digit(lo) == value
}
