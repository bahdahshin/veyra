fn add(x: u32, y: u32) -> u32 { x + y }
proof wraps() { add(4294967295u32, 1u32) == 0u32 }
