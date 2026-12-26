// Pure postconditions. Each caller re-evaluates its obligations.
fn pair_ordered(pair: [u8; 2]) -> bool {
    get(pair, 0u32) <= get(pair, 1u32)
}
fn pair_permutation(x: u8, y: u8, pair: [u8; 2]) -> bool {
    let a = get(pair, 0u32);
    let b = get(pair, 1u32);
    (a == x && b == y) || (a == y && b == x)
}
fn pair_sort_spec(x: u8, y: u8, pair: [u8; 2]) -> bool {
    pair_ordered(pair) && pair_permutation(x, y, pair)
}
fn order_pair(x: u8, y: u8) -> [u8; 2] {
    if x <= y { [x, y] } else { [y, x] }
}
proof order_pair_correct(x: u8, y: u8) {
    pair_sort_spec(x, y, order_pair(x, y))
}
proof duplicates_preserved(x: u8) {
    let sorted = order_pair(x, x);
    get(sorted, 0u32) == x && get(sorted, 1u32) == x
}
