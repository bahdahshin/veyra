use std::{fs, process::Command};
fn main() {
    let bin = std::env::args().nth(1).unwrap();
    fs::write("input", "fn main()->u32{7}").unwrap();
    let vocab = ["-o", "--output", "--freestanding", "dest", "--bad"];
    for len in 0..=4 {
        for mut code in 0..5usize.pow(len) {
            let args = (0..len)
                .map(|_| {
                    let word = vocab[code % 5];
                    code /= 5;
                    word
                })
                .collect::<Vec<_>>();
            let (mut pending, mut free, mut output, mut error) = (false, false, None, None);
            for &a in &args {
                if pending {
                    if output.replace(a).is_some() {
                        error = Some("output supplied twice");
                        break;
                    }
                    pending = false;
                    continue;
                }
                match a {
                    "-o" | "--output" => pending = true,
                    "--freestanding" => free = true,
                    _ => {
                        error = Some("unknown or incomplete option");
                        break;
                    }
                }
            }
            if error.is_none() {
                if pending {
                    error = Some("unknown or incomplete option");
                } else if output.is_none() {
                    error = Some("Usage:");
                }
            }
            let r = Command::new(&bin)
                .args(["emit-rust", "input"])
                .args(&args)
                .output()
                .unwrap();
            assert_eq!(
                r.status.code(),
                Some(i32::from(error.is_some())),
                "{args:?}"
            );
            assert!(r.stdout.is_empty());
            if let Some(msg) = error {
                assert!(String::from_utf8_lossy(&r.stderr).contains(msg), "{args:?}");
            } else {
                let name = output.unwrap();
                let s = fs::read_to_string(name).unwrap();
                assert_eq!(s.contains("#![no_std]"), free);
                assert!(s.contains("vy_fn_main"));
                fs::remove_file(name).unwrap();
            }
            for v in vocab {
                assert!(!std::path::Path::new(v).exists());
            }
        }
    }
}
