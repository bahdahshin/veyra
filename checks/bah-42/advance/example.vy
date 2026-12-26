fn digit(x: u8) -> bool { x >= 48u8 && x <= 57u8 }

fn decimal(pair: [u8; 2]) -> u8 {
    let high = get(pair, 0);
    let low = get(pair, 1);
    if digit(high) && digit(low) {
        (high - 48u8) * 10u8 + (low - 48u8)
    } else {
        255u8
    }
}

proof decode(a: u8, b: u8) {
    let value = decimal([a, b]);
    if digit(a) && digit(b) {
        value <= 99u8 && value / 10u8 + 48u8 == a && value % 10u8 + 48u8 == b
    } else {
        value == 255u8
    }
}

fn main() -> u32 {
    if decimal([52u8, 50u8]) == 42u8 { 42 } else { 0 }
}
