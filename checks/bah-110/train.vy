fn update(w: u32) -> u32 { (w + 4u32) / 2u32 }
fn square(x: u32) -> u32 { x * x }
fn loss(w: u32) -> u32 {
    square(if w < 2u32 { 2u32 - w } else { w - 2u32 }) + square(6u32 - w)
}
proof progress(second: bool) {
    let w = if second { 2u32 } else { 0u32 };
    loss(update(w)) < loss(w)
}
fn main() -> u32 { update(update(0u32)) }
