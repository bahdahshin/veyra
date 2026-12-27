#[repr(C)]
#[derive(Clone, Copy)]
struct Buffer<const N: usize>([u8; N]);
extern "C" {
    fn vy_fn_dispatch(f: extern "C" fn(u8) -> u8, x: u8, b: bool) -> u8;
    fn vy_fn_read(x: Buffer<2>, i: u32) -> u8;
    fn vy_fn_copy(x: Buffer<256>) -> Buffer<256>;
}
extern "C" fn inc(x: u8) -> u8 {
    x.wrapping_add(1)
}
#[no_mangle]
pub extern "C" fn veyra_trap(l: u32, c: u32) -> ! {
    std::process::exit(if (l, c) == (2, 29) { 42 } else { 1 })
}
fn main() {
    // repr(C) buffers are initialized, the callback is live and trap never returns.
    unsafe {
        if let Some(i) = std::env::args().nth(1) {
            vy_fn_read(Buffer([1, 2]), i.parse().unwrap());
            panic!("trap returned")
        }
        for x in 0..=255 {
            assert_eq!(vy_fn_dispatch(inc, x, false), x);
            assert_eq!(vy_fn_dispatch(inc, x, true), inc(x));
        }
        let bytes = Buffer(std::array::from_fn(|i| i as u8));
        assert_eq!(vy_fn_copy(bytes).0, bytes.0);
        for i in 0..=1 {
            assert_eq!(vy_fn_read(Buffer([10, 9]), i), 10 - i as u8);
        }
    }
}
