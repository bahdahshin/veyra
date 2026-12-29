proof erased(x: bool) { x || !x }
fn main()->u32 {
    let x = 255u8 + 1u8;
    if x == 0u8 && (true || 1 / 0 == 1) {
        if 9 % 4 == 1 { 0 - 1 } else { 1 / 0 }
    } else { 0 }
}
