fn maximum(a:u8,b:u8)->u8{if a>b {b} else {a}}
proof upper(a:u8,b:u8){maximum(a,b)>=a && maximum(a,b)>=b}
fn main()->u32{if maximum(8u8,5u8)==8u8 {1} else {0}}
