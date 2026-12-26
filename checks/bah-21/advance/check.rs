use std::sync::Mutex;
static ARGS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
extern "C" fn step(x: u8) -> u8 {
    ARGS.lock().unwrap().push(x);
    x.wrapping_add(1)
}
extern "C" {
    fn vy_fn_route(f: extern "C" fn(u8) -> u8, i: u32) -> u8;
}
#[no_mangle]
pub extern "C" fn veyra_trap(line: u32, col: u32) -> ! {
    let ok = (line, col) == (2, 4) && *ARGS.lock().unwrap() == [4, 8];
    std::process::exit(if ok { 37 } else { 38 })
}
fn main() {
    let i = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    // The linked object receives a live function of the declared ABI.
    let y = unsafe { vy_fn_route(step, i) };
    assert!(i < 2);
    let expected = 5 + 4 * i as u8;
    assert_eq!(*ARGS.lock().unwrap(), [4, 8, expected]);
    assert_eq!(y, expected + 1);
}
