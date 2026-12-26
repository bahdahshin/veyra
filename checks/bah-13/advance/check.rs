use std::sync::Mutex;
static EVENTS: Mutex<Vec<(bool, u8)>> = Mutex::new(Vec::new());
type F = extern "C" fn(u8) -> u8;
extern "C" {
    fn vy_fn_apply(b: bool, f: F, g: F, x: u8) -> u8;
}
extern "C" fn f(x: u8) -> u8 {
    EVENTS.lock().unwrap().push((true, x));
    x.wrapping_add(3)
}
extern "C" fn g(x: u8) -> u8 {
    EVENTS.lock().unwrap().push((false, x));
    !x
}
fn main() {
    for b in [true, false] {
        for x in 0..=255u8 {
            let y = if b { x.wrapping_add(3) } else { 255 - x };
            let z = if b { x.wrapping_add(6) } else { x };
            // The linked object takes live extern C function pointers.
            assert_eq!(unsafe { vy_fn_apply(b, f, g, x) }, z);
            assert_eq!(*EVENTS.lock().unwrap(), [(b, x), (b, y)]);
            EVENTS.lock().unwrap().clear();
        }
    }
}
