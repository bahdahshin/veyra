fn next(x:u8)->u8{x+1u8}
proof roundtrip(x:u8){next(x)-1u8==x}
fn main()->u32{if next(255u8)==0u8 {1} else {0}}
