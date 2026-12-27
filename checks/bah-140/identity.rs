#[repr(C)]
struct Info {
    filename: *const std::ffi::c_char,
    base: *const c_void,
    name: *const std::ffi::c_char,
    symbol: *const c_void,
}
#[link(name = "dl")]
extern "C" {
    fn dladdr(address: *const c_void, info: *mut Info) -> c_int;
}
fn identity() {
    let entry = bcmp as *const c_void;
    let mut info = std::mem::MaybeUninit::uninit();
    // SAFETY: GNU dladdr initializes Dl_info on success. The dependency
    // stays mapped while the process uses this borrowed loader string.
    unsafe {
        assert_ne!(dladdr(entry, info.as_mut_ptr()), 0);
        let info = info.assume_init();
        assert!(!info.filename.is_null() && !info.base.is_null());
        println!("{}", std::ffi::CStr::from_ptr(info.filename).to_str().unwrap());
        println!("offset={:#x}", entry.addr().checked_sub(info.base.addr()).unwrap());
    }
}
