// A pure library with no main. Clamp at the largest byte before adding.
fn bump(x: u8) -> u8 {
    if x == 255u8 { x } else { x + 1u8 }
}
proof monotone_step(x: u8) { bump(x) >= x }
proof at_limit() { bump(255u8) == 255u8 }
