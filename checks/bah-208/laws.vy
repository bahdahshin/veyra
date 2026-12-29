fn up(x:u8)->u8 { x+1u8 }
fn down(x:u8)->u8 { x-1u8 }
fn pick(b:bool)->fn(u8)->u8 { if b {up} else {down} }
fn apply(f:fn(u8)->u8,x:u8)->u8 { f(x) }
proof callbacks(b:bool) {
    let f=pick(b);
    let r=apply(f,0u8);
    let buffer=[r, 0u8, 255u8];
    get(buffer,0)==if b {1u8} else {255u8}
}
proof partial(x:u8) {
    x==0u8 || (x/x==1u8 && x%x==0u8 && x<=255u8 && x>=1u8)
}
proof wrap() {
    4294967295*2+2==0 && 0-1>1 && 255u8+1u8<1u8 &&
    !(false && 1/0!=1) && (true || get([0u8],4294967295)==0u8)
}
