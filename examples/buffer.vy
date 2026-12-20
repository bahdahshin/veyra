// A functional computation and a finite proof, used in a byte-buffer program.
fn increment(x: u8) -> u8 { x + 1u8 }
fn apply(f: fn(u8)->u8, x: u8) -> u8 { f(x) }
fn select(index: u32) -> u8 {
    let bytes = [10u8, 20u8, 30u8, 40u8];
    get(bytes, index)
}
proof increment_wraps(x: u8) { increment(x) - 1u8 == x }
proof buffer_invariant(first: bool, second: bool) {
    let index = if first { 0u32 } else { 2u32 } + if second { 0u32 } else { 1u32 };
    select(index) == if first {
        if second { 10u8 } else { 20u8 }
    } else {
        if second { 30u8 } else { 40u8 }
    }
}
fn main() -> u32 {
    let value = apply(increment, select(2u32));
    if value == 31u8 { 31u32 } else { 0u32 }
}
