use std::{fs, process::Command};
use veyra::{
    backend::{emit, Mode},
    Program,
};

const SOURCE: &str = "proof sound(){true} fn main()->u32{13}";
const OLD: &[u8] = b"old file";
const NEW: &[u8] = b"\x00native\xffstub\n";

#[test]
fn compiler_boundary() {
    let exe = std::env::current_exe().unwrap();
    let tmp = exe.parent().unwrap();
    let compiler = tmp.join("recorder");
    let root = std::env::current_dir().unwrap();
    let staging = tmp.join("directory with spaces");
    fs::create_dir(&staging).unwrap();
    fs::write(
        tmp.join("recorder.rs"),
        r#"
use std::{env,fs,path::Path};
fn main() {
    let args:Vec<_>=env::args().skip(1).collect();
    let (flags,paths)=args.split_at(args.len()-3);
    assert_eq!(paths[1],"-o");
    assert_eq!(Path::new(&paths[0]).parent(),Path::new(&paths[2]).parent());
    // Simulate a changed user source after the verified Rust handoff.
    fs::write("in.vy","proof sound(){false}").unwrap();
    fs::write("flags",flags.join(" ")).unwrap();
    fs::copy(&paths[0],"recorded.rs").unwrap();
    let outcome=env::var("OUTCOME").unwrap();
    if outcome!="missing" {
        fs::write(&paths[2],b"\x00native\xffstub\n").unwrap();
    }
    if outcome=="failure" {std::process::exit(7)}
}
"#,
    )
    .unwrap();
    assert!(Command::new("rustc")
        .current_dir(tmp)
        .arg("recorder.rs")
        .status()
        .unwrap()
        .success());
    for (command, mode) in [("build", Mode::Hosted), ("object", Mode::Freestanding)] {
        for outcome in ["success", "failure", "missing", "rejected"] {
            let directory = tmp.join(format!("{command}-{outcome}"));
            fs::create_dir(&directory).unwrap();
            let input = if outcome == "rejected" {
                "proof sound(){false}"
            } else {
                SOURCE
            };
            fs::write(directory.join("in.vy"), input).unwrap();
            let path = directory.join("result with spaces");
            fs::write(&path, OLD).unwrap();
            let output = Command::new(root.join("target/debug/veyra"))
                .current_dir(&directory)
                .args([command, "in.vy", "--output", "result with spaces"])
                .env("VEYRA_RUSTC", &compiler)
                .env("OUTCOME", outcome)
                .env("TMPDIR", &staging)
                .output()
                .unwrap();
            assert_eq!(output.status.success(), outcome == "success", "{output:?}");
            assert_eq!(
                fs::read(&path).unwrap(),
                if outcome == "success" { NEW } else { OLD }
            );
            assert_eq!(fs::read_dir(&staging).unwrap().count(), 0);
            assert_eq!(
                fs::read_dir(&directory).unwrap().count(),
                if outcome == "rejected" { 2 } else { 4 }
            );
            if outcome == "rejected" {
                continue;
            }
            let expected = emit(&Program::load(SOURCE).unwrap(), mode).unwrap();
            assert_eq!(
                fs::read_to_string(directory.join("recorded.rs")).unwrap(),
                expected
            );
            let mut flags=String::from("--edition=2021 --crate-name=veyra_program -C opt-level=2 -C panic=abort -C overflow-checks=off -C debug-assertions=off");
            if command == "object" {
                flags.push_str(
                    " --crate-type=lib --emit=obj -C relocation-model=static -C no-redzone=yes",
                );
            }
            assert_eq!(fs::read_to_string(directory.join("flags")).unwrap(), flags);
        }
    }
}
