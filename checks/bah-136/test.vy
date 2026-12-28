fn dispatch(f:fn(u8)->u8,x:u8,b:bool)->u8{if b{f(x)}else{x}}
fn read(x:[u8;2],i:u32)->u8{get(x,i)}
fn copy(x:[u8;256])->[u8;256]{x}
