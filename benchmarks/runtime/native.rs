use std::{hint::black_box, time::Instant};

extern "C" {
    fn vy_fn_max_byte(a: u8, b: u8) -> u8;
}

fn maximum(a: u8, b: u8) -> u8 {
    // The runner links exactly the two-byte scalar ABI in arithmetic.vy.
    // All bit patterns are valid and there are no pointer arguments.
    unsafe { vy_fn_max_byte(a, b) }
}

fn main() {
    let mut expected = 0u64;
    for x in 0..=255u8 {
        for y in 0..=255u8 {
            assert_eq!(maximum(x, y), x.max(y));
            expected += x.max(y) as u64;
        }
    }
    const ROUNDS: u64 = 64;
    for trial in 1..=5 {
        let mut total = 0u64;
        let start = Instant::now();
        for _ in 0..ROUNDS {
            for x in 0..=255u8 {
                for y in 0..=255u8 {
                    total += maximum(black_box(x), black_box(y)) as u64;
                }
            }
        }
        let elapsed = start.elapsed();
        assert_eq!(total, expected * ROUNDS);
        let calls = ROUNDS * 65536;
        println!(
            "max_byte trial={trial} calls={calls} ns_per_call={:.3}",
            elapsed.as_nanos() as f64 / calls as f64
        );
    }
}
