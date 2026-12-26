fn successor(x: u8) -> u8 { x + 1u8 }
fn double(x: u8) -> u8 { x * 2u8 }
fn choose(scale: bool) -> fn(u8)->u8 {
    if scale { double } else { successor }
}
fn compose_at(f: fn(u8)->u8, g: fn(u8)->u8, x: u8) -> u8 { f(g(x)) }
fn dispatch(select_fn: fn(bool)->fn(u8)->u8, scale: bool, x: u8) -> u8 {
    select_fn(scale)(x)
}
fn model(scale: bool, x: u8) -> u8 {
    if scale { x + x } else { x + 1u8 }
}
proof nested_selection(a: bool, b: bool, c: bool, x: u8) {
    let f = choose(a);
    let g = choose(b);
    let h = choose(c);
    let expected = model(a, model(b, model(c, x)));
    compose_at(f, g, h(x)) == expected &&
    f(compose_at(g, h, x)) == expected &&
    dispatch(choose, a, x) == model(a, x)
}
fn main() -> u32 {
    if compose_at(successor, double, 255u8) == 255u8 { 1u32 } else { 0u32 }
}
