use std::sync::atomic::{AtomicU32,Ordering::SeqCst};
static CALLS:AtomicU32=AtomicU32::new(0);
static LAST:AtomicU32=AtomicU32::new(256);
extern "C" fn step(x:u8)->u8 {
    CALLS.fetch_add(1,SeqCst);
    LAST.store(x.into(),SeqCst);
    x.wrapping_mul(3)
}
extern "C" {
    fn vy_fn_dispatch(f:extern "C" fn(u8)->u8,x:u8)->u8;
}
#[no_mangle]
pub extern "C" fn veyra_trap(line:u32,col:u32)->! {
    let slash=include_str!("dispatch.vy").find('/').unwrap() as u32+1;
    let ok=line==1 && col==slash && CALLS.load(SeqCst)==1 && LAST.load(SeqCst)==0;
    std::process::exit(if ok {77}else{78})
}
fn main(){
    if std::env::args().len()>1 {
        unsafe {vy_fn_dispatch(step,0);}
        std::process::exit(79)
    }
    for x in 1..=255u8 {
        let result=unsafe{vy_fn_dispatch(step,x)};
        assert_eq!(result, x.wrapping_mul(3)/x);
        assert_eq!(CALLS.load(SeqCst),x as u32);
        assert_eq!(LAST.load(SeqCst),x as u32);
    }
}
