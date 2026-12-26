// Four-byte-aligned bump reservations. A successful new cursor is nonzero.
fn arena_padding(cursor: u32) -> u32 {
    (4u32 - cursor % 4u32) % 4u32
}
fn arena_reserve(cursor: u32, size: u32, capacity: u32) -> u32 {
    let pad = arena_padding(cursor);
    if size == 0u32 || cursor > capacity || pad > capacity - cursor {
        0u32
    } else {
        let start = cursor + pad;
        if size <= capacity - start { start + size } else { 0u32 }
    }
}
proof all_alignment_classes(lo: bool, hi: bool) {
    let cursor = if lo { 1u32 } else { 0u32 } + if hi { 2u32 } else { 0u32 };
    let end = arena_reserve(cursor, 3u32, 7u32);
    end >= cursor + 3u32 && end <= 7u32 && (end - 3u32) % 4u32 == 0u32
}
proof last_word() {
    arena_reserve(4294967292u32, 3u32, 4294967295u32) == 4294967295u32 &&
    arena_reserve(4294967292u32, 4u32, 4294967295u32) == 0u32 &&
    arena_reserve(4294967295u32, 1u32, 4294967295u32) == 0u32
}
