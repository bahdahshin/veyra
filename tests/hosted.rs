use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};
use veyra::{
    backend::{emit, Mode},
    Program,
};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn hosted_byte_streams() {
    let dir = std::env::temp_dir().join(format!("veyra-hex-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let _cleanup = Scratch(dir.clone());
    let checked = Program::load(include_str!("../library/hosted/hex.vy")).unwrap();
    assert!(checked.reports[0].contains(", 256 cases;"));
    fs::write(
        dir.join("formatter.rs"),
        emit(&checked, Mode::Freestanding).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("stream.rs"),
        include_str!("../library/hosted/stream.rs"),
    )
    .unwrap();
    fs::write(
        dir.join("main.rs"),
        include_str!("../library/hosted/main.rs"),
    )
    .unwrap();
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    for args in [
        &["--crate-type=rlib", "formatter.rs"][..],
        &["main.rs", "--extern", "formatter=libformatter.rlib"],
    ] {
        let out = Command::new(&rustc)
            .arg("--edition=2021")
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let exe = dir.join(format!("main{}", std::env::consts::EXE_SUFFIX));
    let data: Vec<_> = (0..=255u8).cycle().take(2051).collect();
    let expected: String = data.iter().map(|v| format!("{v:02X}")).collect();
    let source = dir.join("input file");
    fs::write(&source, &data).unwrap();
    let result = Command::new(&exe).arg(&source).output().unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, expected.as_bytes());

    let mut child = Command::new(&exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"Hi").unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"4869");

    let empty = Command::new(&exe).output().unwrap();
    assert!(empty.status.success() && empty.stdout.is_empty());
    for args in [vec![dir.join("missing")], vec![source.clone(), source]] {
        let result = Command::new(&exe).args(args).output().unwrap();
        assert!(!result.status.success() && result.stdout.is_empty());
    }
}
