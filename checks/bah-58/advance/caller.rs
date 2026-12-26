type Callback = extern "C" fn(u8) -> u8;
extern "C" {
    fn vy_fn_choose(b: bool, f: Callback, g: Callback, x: u8) -> u8;
}
extern "C" fn up(x: u8) -> u8 { x.wrapping_add(1) }
extern "C" fn down(x: u8) -> u8 { x.wrapping_sub(1) }

fn main() {
    for x in 0..=255 {
        for b in [false, true] {
            // Both callback addresses remain live for the entire call.
            let result = unsafe { vy_fn_choose(b, up, down, x) };
            if result != if b { up(x) } else { down(x) } {
                std::process::exit(42);
            }
        }
    }
}
