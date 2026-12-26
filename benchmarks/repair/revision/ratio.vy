fn ratio(x:u8)->u8{if x==0u8 {1u8} else {x/x}}
proof self_ratio(x:u8){ratio(x)==1u8}
fn main()->u32{if ratio(0u8)==1u8 {1} else {0}}
