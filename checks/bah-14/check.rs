use std::{fmt::Write, fs, process::Command};
use veyra::{
    backend::{emit, Mode},
    Program,
};

#[test]
fn unicode_wrapper_and_erased_claims() {
    let exe = std::env::current_exe().unwrap();
    let tmp = exe.parent().unwrap();
    let all: String = (0..=0x7ff)
        .chain([0x800, 0xd7ff, 0xe000, 0xffff, 0x10000, 0x10ffff])
        .map(|n| char::from_u32(n).unwrap())
        .collect();
    for text in ["", all.as_str()] {
        let mut encoded = String::new();
        for unit in text.encode_utf16() {
            write!(encoded, "\\u{unit:04X}").unwrap();
        }
        let source = format!("fn main()->unit{{print(\"{encoded}\")}}");
        let plain = Program::load(&source).unwrap();
        let with_proof = format!(
            "proof hidden(t:bool){{let bytes=[2u8,3u8]; get(bytes,0)==2u8 && (t || !t)}}\n{source}"
        );
        let checked = Program::load(&with_proof).unwrap();
        assert_eq!(checked.reports.len(), 1);
        assert!(Program::load(&with_proof.replace("==2u8", "==3u8")).is_err());
        assert_eq!(checked.reference_output().unwrap(), text.as_bytes());
        let rust = emit(&checked, Mode::Hosted).unwrap();
        assert_eq!(rust, emit(&plain, Mode::Hosted).unwrap());
        assert!(emit(&checked, Mode::Freestanding).is_err());
        assert_eq!(rust.matches("write_all(").count(), 1);
        let (_, tail) = rust.split_once("write_all(&[").unwrap();
        let (literals, _) = tail.split_once("])").unwrap();
        let expected = text
            .as_bytes()
            .iter()
            .map(|n| format!("{n}u8"))
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(literals, expected);
        fs::write(tmp.join("out.rs"), rust).unwrap();
        assert!(Command::new("rustc")
            .current_dir(tmp)
            .args(["--edition=2021", "out.rs", "-o", "out"])
            .status()
            .unwrap()
            .success());
        let output = Command::new(tmp.join("out")).output().unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout, text.as_bytes());
    }
}
