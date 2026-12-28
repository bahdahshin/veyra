#[repr(C)]
struct Bytes([u8; 4]);
extern "C" { fn vy_fn_read(b: Bytes, i: u32) -> u8; }
#[no_mangle]
pub extern "C" fn veyra_trap(line: u32, column: u32) -> ! {
    println!("trap {line}:{column}");
    std::process::exit(35)
}
#[inline(never)]
extern "C" fn update(index: &mut u32, value: u32) {
    *index = std::hint::black_box(value);
}
fn main() {
    let read = |i| unsafe { vy_fn_read(Bytes([91, 1, 2, 3]), i) };
    let mut i = 0;
    assert_eq!(read(i), 91);
    update(&mut i, 4);
    if std::env::args().nth(1).as_deref() == Some("restore") {
        update(&mut i, 0);
    }
    assert_eq!(read(i), 91);
}
