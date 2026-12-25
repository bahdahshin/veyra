//! Connect the local indexing model to typed emission and compiled behavior.
use super::{accepts, emit, ok, rustc, text, Mode, Temp};
use std::fmt::Write;
use std::fs;
use std::process::Command;

fn fixture() -> String {
    let mut source = String::new();
    for n in 1..=256 {
        writeln!(
            source,
            "fn read{n}(b: [u8; {n}], i: u32) -> u8 {{\n  get(b, i)\n}}"
        )
        .unwrap();
    }
    // At i=0 the first argument can trap before the second divides by zero.
    source.push_str(
        "fn nested(first: bool, i: u32) -> u8 {
  get(
    if first { [get([91u8], i - 1)] } else { [17u8] },
    1 / i
  )
}
fn main() -> u32 { 0 }",
    );
    source
}

fn check_template(code: &str, mode: Mode) {
    // Bind the symbolic N to both the field layout and the guard. Require
    // exactly the checked temporary to reach the sole unchecked read.
    assert_eq!(code.matches(".get_unchecked(").count(), 256 + 2);
    if mode == Mode::Freestanding {
        assert!(code.contains("fn veyra_trap(line:u32, column:u32) -> !;"));
    }
    for n in 1..=256 {
        let line = 3 * n - 1;
        let b = 2 * n - 2;
        let i = b + 1;
        let trap = match mode {
            Mode::Hosted => format!(
                r#"{{ eprintln!("veyra runtime: {line}:3: buffer index out of bounds"); std::process::exit(1) }}"#
            ),
            Mode::Freestanding => format!("unsafe {{ veyra_trap({line}u32,3u32) }}"),
        };
        assert!(code.contains(&format!("struct VyBuf{n} {{ pub data:[u8;{n}] }}")));
        let expected = format!(
            "fn vy_fn_read{n}(p0:VyBuf{n},p1:u32) -> u8 {{ {{ let v{b}=p0; let v{i}:u32=p1; \
             if v{i}>={n}u32 {{ {trap}; }} unsafe {{ *v{b}.data.get_unchecked(v{i} as usize) }} }} }}"
        );
        assert!(code.contains(&expected), "{mode:?} mismatch at length {n}");
    }
}

// Compile the generated library independently so the test runner can
// provide the freestanding trap symbol and observe non-returning paths.
fn caller() -> String {
    let mut code = String::from(
        r#"
use generated::*;
#[no_mangle]
pub extern "C" fn veyra_trap(line: u32, column: u32) -> ! {
    eprintln!("{line}:{column}");
    std::process::exit(77)
}
fn main() {
    let bytes: [u8; 256] = std::array::from_fn(|i| i as u8);
    let mut args = std::env::args().skip(1);
    let read = |n: usize, i: u32| -> u8 {
        match n {
"#,
    );
    for n in 1..=256 {
        writeln!(
            code,
            "{n} => vy_fn_read{n}(VyBuf{n} {{ data: bytes[..{n}].try_into().unwrap() }}, i),"
        )
        .unwrap();
    }
    code.push_str(
        r#"
            _ => unreachable!(),
        }
    };
    if let Some(length) = args.next() {
        if length == "nested" {
            let first = args.next().unwrap().parse().unwrap();
            let i = args.next().unwrap().parse().unwrap();
            panic!("invalid nested read returned {}", vy_fn_nested(first, i));
        }
        let n = length.parse().unwrap();
        let i = args.next().unwrap().parse().unwrap();
        let value = read(n, i);
        panic!("invalid read returned {value}");
    }
    assert_eq!(vy_fn_nested(false, u32::MAX), 17);
    for n in 1..=256 {
        for i in 0..n {
            assert_eq!(read(n, i as u32), bytes[i]);
        }
    }
}
"#,
    );
    code
}

#[test]
fn emitted_indexing_all_lengths() {
    let source = fixture();
    let program = accepts(&source);
    let tmp = Temp::new();
    fs::write(tmp.0.join("caller.rs"), caller()).unwrap();
    for mode in [Mode::Hosted, Mode::Freestanding] {
        let code = emit(&program, mode).unwrap();
        check_template(&code, mode);
        fs::write(tmp.0.join("generated.rs"), code).unwrap();
        for args in [
            &["--crate-type=rlib", "-O", "generated.rs"][..],
            &[
                "caller.rs",
                "--extern",
                "generated=libgenerated.rlib",
                "-o",
                "reads",
            ],
        ] {
            ok(&Command::new(rustc())
                .current_dir(&tmp.0)
                .arg("--edition=2021")
                .args(args)
                .output()
                .unwrap());
        }
        let bin = tmp.0.join("reads");
        ok(&Command::new(&bin).output().unwrap());
        for (first, i, site, reason) in [
            ("true", "0", "get([91u8]", "buffer index out of bounds"),
            ("false", "0", "/ i", "division by zero"),
            ("true", "1", "get(\n", "buffer index out of bounds"),
        ] {
            let prefix = source.split_once(site).unwrap().0;
            let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
            let column = prefix.rsplit('\n').next().unwrap().len() + 1;
            let out = Command::new(&bin)
                .args(["nested", first, i])
                .output()
                .unwrap();
            let (status, message) = match mode {
                Mode::Hosted => (1, format!("veyra runtime: {line}:{column}: {reason}")),
                Mode::Freestanding => (77, format!("{line}:{column}")),
            };
            assert_eq!(out.status.code(), Some(status), "{}", text(&out));
            assert_eq!(text(&out).trim(), message);
        }
        for n in 1..=256u32 {
            let line = 3 * n - 1;
            let (status, message) = match mode {
                Mode::Hosted => (
                    1,
                    format!("veyra runtime: {line}:3: buffer index out of bounds"),
                ),
                Mode::Freestanding => (77, format!("{line}:3")),
            };
            for i in [n, u32::MAX] {
                let out = Command::new(&bin)
                    .arg(n.to_string())
                    .arg(i.to_string())
                    .output()
                    .unwrap();
                assert_eq!(
                    out.status.code(),
                    Some(status),
                    "{mode:?} n={n} i={i}: {}",
                    text(&out)
                );
                assert_eq!(text(&out).trim(), message);
            }
        }
    }
}
