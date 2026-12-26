use std::{fs, path::PathBuf};
fn main() {
    let dir = PathBuf::from(std::env::args_os().nth(1).unwrap());
    for frame in ["2ty", "4expr", "6expect", "3pop"] {
        let raw = fs::read(dir.join(frame)).unwrap();
        let pop = frame == "3pop";
        let cert = fs::read_to_string(if pop {
            "proofs/pop.x86_64"
        } else {
            "proofs/callers.x86_64"
        })
        .unwrap();
        let mut active = pop;
        let mut end = 0;
        for line in cert.lines() {
            let mut w = line.split_whitespace();
            let off = w.next().unwrap();
            let Some(hex) = w.next() else {
                if !pop {
                    active = off == frame;
                }
                continue;
            };
            if !active || hex.starts_with("R_") {
                continue;
            }
            let start = usize::from_str_radix(off.trim_end_matches(':'), 16).unwrap();
            assert!(start >= end);
            assert!(end != 0 || start == 0);
            assert!((2..=30).contains(&hex.len()) && hex.len() % 2 == 0);
            end = start + hex.len() / 2;
            for (i, b) in raw[start..end].iter().enumerate() {
                assert_eq!(
                    *b,
                    u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap(),
                    "{frame} at {start:x}"
                );
            }
        }
        assert!(end > 0);
        println!("{frame} last checked end {end:x}");
    }
}
