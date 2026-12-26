extern "C" { fn vy_fn_turn(x: u8) -> u8; }
fn main() {
    for x in 0..=255u16 {
        // Linked Veyra object exports this pure byte-to-byte function.
        assert_eq!(unsafe { vy_fn_turn(x as u8) }, ((3*x + 3) % 256) as u8);
    }
}
