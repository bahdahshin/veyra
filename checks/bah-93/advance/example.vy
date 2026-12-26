fn map_pair(f: fn(u8)->u8, xs: [u8; 2]) -> [u8; 2] {
    [f(get(xs, 0)), f(get(xs, 1))]
}
fn double(x: u8) -> u8 { x + x }
fn inc(x: u8) -> u8 { x + 1u8 }
fn compose(g: fn(u8)->u8, f: fn(u8)->u8, x: u8) -> u8 { g(f(x)) }
fn next_even(x: u8) -> u8 { compose(double, inc, x) }

proof fused(a: u8, b: u8) {
    let first = map_pair(double, map_pair(inc, [a, b]));
    let second = map_pair(next_even, [a, b]);
    get(first, 0) == get(second, 0) && get(first, 1) == get(second, 1)
}

fn main() -> u32 {
    if get(map_pair(next_even, [0u8, 20u8]), 1) == 42u8 { 42 } else { 0 }
}
