fn bump(x: u8) -> u8 { x + 1u8 }
fn twice(x: u8) -> u8 { bump((bump(x))) }
proof inverse(x: u8) { twice(x) - 2u8 == x }

fn sum_pair(pair: [u8; 2]) -> u8 {
    get(pair, 0u32) + get(pair, 1u32)
}

fn main() -> u32 {
    let total = sum_pair([1u8, 2u8]);
    if twice(total) == 5u8 { 5u32 } else { 0u32 }
}
