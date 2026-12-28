fn reverse(active: bool, incoming: u32) -> u32 {
    if active { incoming } else { 0 }
}
proof gate(active: bool) {
    reverse(active, 1065353216) == if active { 1065353216 } else { 0 }
}
