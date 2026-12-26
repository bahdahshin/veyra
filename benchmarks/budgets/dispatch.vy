fn step(x: u8) -> u8 { x * 3u8 + 1u8 }
fn twice(f: fn(u8)->u8, x: u8) -> u8 { f(f(x)) }
fn fixed(x: u8) -> u8 { twice(step, x) }
fn direct(x: u8) -> u8 { step(step(x)) }
proof same(x: u8) { fixed(x) == direct(x) }
