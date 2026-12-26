use veyra::Program;

#[test]
fn arena_contracts() {
    let p = Program::load(include_str!("../library/freestanding/arena.vy")).unwrap();
    assert_eq!(p.reports.len(), 2);
    assert!(p.reports[0].contains(", 4 cases;"));
    assert!(p.reports[1].contains(", 1 cases;"));
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn arena_static_startup() {
    use std::{fs, path::PathBuf, process::Command};
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let dir = std::env::temp_dir().join(format!("veyra-arena-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = Scratch(dir.clone());
    let obj = dir.join("arena.o");
    let exe = dir.join("startup");
    let output = Command::new(env!("CARGO_BIN_EXE_veyra"))
        .args(["object", "library/freestanding/arena.vy", "-o"])
        .arg(&obj)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let link = Command::new(rustc)
        .args([
            "--edition=2021",
            "-Cpanic=abort",
            "-Copt-level=2",
            "-Crelocation-model=static",
            "-Cno-redzone=yes",
            "-Clink-arg=-nostdlib",
            "-Clink-arg=-static",
        ])
        .arg(format!("-Clink-arg={}", obj.display()))
        .args(["library/freestanding/start.rs", "-o"])
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        link.status.success(),
        "{}",
        String::from_utf8_lossy(&link.stderr)
    );
    assert_eq!(Command::new(exe).status().unwrap().code(), Some(0));
}
