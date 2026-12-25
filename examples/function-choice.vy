// Select a function by value, then use it twice without a loop.
fn double(n: u32) -> u32 { n * 2u32 }
fn step(n: u32) -> u32 { n + 1u32 }
fn choose(scale: bool) -> fn(u32)->u32 {
    if scale { double } else { step }
}
fn twice(f: fn(u32)->u32, n: u32) -> u32 { f(f(n)) }
proof check_choice(scale: bool) {
    twice(choose(scale), 10u32) == if scale { 40u32 } else { 12u32 }
}
fn main() -> u32 { twice(choose(true), 10u32) }
