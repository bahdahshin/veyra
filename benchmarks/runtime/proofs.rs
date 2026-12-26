use std::{env, fs, hint::black_box, time::Instant};

fn main() {
    for file in env::args().skip(1) {
        let source = fs::read_to_string(&file).unwrap();
        let defs = veyra::parse(&source).unwrap();
        let verify = || veyra::verify(black_box(&defs), veyra::MAX_STEPS).unwrap();
        let expected = verify();
        assert!(!expected.is_empty());
        for trial in 1..=5 {
            let start = Instant::now();
            let result = verify();
            let elapsed = start.elapsed();
            assert_eq!(result, expected);
            println!(
                "{file} verify_trial={trial} elapsed_ns={}",
                elapsed.as_nanos()
            );
        }
    }
}
