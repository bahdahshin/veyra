fn blend(x:u8)->u8 { if x == 0u8 {255u8} else {128u8 / x} }
fn select(x:u8)->u8 { let bytes = [x, blend(x)]; get(bytes, 1u32) }
proof agrees(x:u8) { select(x) == if x == 0u8 {255u8} else {128u8 / x} }
