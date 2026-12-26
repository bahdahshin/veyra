fn pick(x:bool)->u8{get([7u8,9u8],if x {1u32} else {0u32})}
proof selection(x:bool){pick(x)==if x {9u8} else {7u8}}
fn main()->u32{if pick(true)==9u8 {1} else {0}}
