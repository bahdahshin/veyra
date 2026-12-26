fn add_one(word: [u8; 2]) -> [u8; 2] {
    let low = get(word, 0) + 1u8;
    let high = get(word, 1);
    [low, if low == 0u8 { high + 1u8 } else { high }]
}

fn sub_one(word: [u8; 2]) -> [u8; 2] {
    let low = get(word, 0);
    let high = get(word, 1);
    [low - 1u8, if low == 0u8 { high - 1u8 } else { high }]
}

proof inverse(lo: u8, hi: u8) {
    let sum = add_one([lo, hi]);
    let restored = sub_one(sum);
    get(restored, 0) == lo && get(restored, 1) == hi
}

fn main() -> u32 {
    if get(add_one([255u8, 41u8]), 1) == 42u8 { 42 } else { 0 }
}
