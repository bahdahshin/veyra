use profile::{Owned, Wire};
extern "C" {
    fn vy_fn_first(x: Wire<1>) -> u8;
    fn vy_fn_last(x: Wire<256>) -> u8;
}
#[no_mangle]
pub extern "C" fn veyra_trap(_: u32, _: u32) -> ! {
    std::process::abort()
}
fn main() {
    assert_eq!(std::mem::size_of::<Wire<256>>(), 256);
    assert_eq!(std::mem::align_of::<Wire<256>>(), 1);
    let mut x = Owned::new([13; 256]);
    let a = x.share();
    let b = x.share();
    assert!(std::ptr::eq(a, b));
    assert_eq!(a.get(256), None);
    let original = x.copy_bytes();
    x.edit()[255] = 42;
    assert_eq!(original.share()[255], 13);
    // SAFETY: signatures match the generated repr(C) structs and every byte is initialized.
    unsafe {
        assert_eq!(vy_fn_first(Owned::new([13]).transfer()), 13);
        assert_eq!(vy_fn_last(x.transfer()), 42);
    }
}
