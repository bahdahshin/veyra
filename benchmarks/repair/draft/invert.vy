fn invert(x:bool)->bool{!x}
proof involution(x:bool){invert(invert(x))==x}
fn main()->u32{if invert(false){1}else{0}}
