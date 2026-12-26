use std::{fmt::Write, fs, process::Command};
use veyra::{
    backend::{emit, Mode},
    Program,
};

#[test]
fn nested_signature_closure() {
    let mut source = String::from("fn main()->u32{0}\n");
    let mut assertions = String::new();
    for n in 1..=256 {
        let ty = format!("fn(fn([u8;{n}],bool)->u32)->fn(u8)->[u8;{n}]");
        writeln!(source, "fn pass{n}(f:{ty})->{ty}{{f}}").unwrap();
        writeln!(
            assertions,
            r#"
            type Input{n}=extern "C" fn(VyBuf{n}, bool)->u32;
            type Output{n}=extern "C" fn(u8)->VyBuf{n};
            type Transform{n}=extern "C" fn(Input{n})->Output{n};
            const _:extern "C" fn(Transform{n})->Transform{n}=vy_fn_pass{n};
        "#
        )
        .unwrap();
    }
    let p = Program::load(&source).unwrap();
    let exe = std::env::current_exe().unwrap();
    let temp = exe.parent().unwrap();
    for mode in [Mode::Hosted, Mode::Freestanding] {
        let generated = emit(&p, mode).unwrap();
        let names: Vec<_> = generated
            .lines()
            .filter_map(|line| line.strip_prefix("pub struct VyBuf"))
            .map(|tail| {
                tail.split_whitespace()
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()
            })
            .collect();
        assert_eq!(names, (1..=256).collect::<Vec<_>>());
        for mutant in [false, true] {
            let checks = if mutant {
                assertions.replace("fn(VyBuf256, bool)", "fn(VyBuf256, u8)")
            } else {
                assertions.clone()
            };
            fs::write(temp.join("audit.rs"), format!("{generated}\n{checks}")).unwrap();
            let result = Command::new("rustc")
                .current_dir(temp)
                .args([
                    "--edition=2021",
                    "--crate-type=lib",
                    "--emit=metadata",
                    "audit.rs",
                ])
                .output()
                .unwrap();
            let errors = String::from_utf8_lossy(&result.stderr);
            if mutant {
                assert!(!result.status.success());
                assert!(errors.contains("E0308"), "{errors}");
            } else {
                assert!(result.status.success(), "{errors}");
            }
        }
    }
}
