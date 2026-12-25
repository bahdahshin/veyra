use std::process::Command;
use veyra::{backend, Program};

#[test]
fn cookbook_outputs_and_domains() {
    let examples: &[(&str, &[u64], Option<&str>)] = &[
        ("greeting", &[], Some("Hello, Veyra!\n")),
        ("division", &[256], Some("1\n")),
        ("function-choice", &[2], Some("40\n")),
        ("packet", &[256], Some("99\n")),
        ("buffer", &[256, 4], Some("31\n")),
        ("arithmetic", &[65536], Some("1\n")),
        ("saturating", &[256, 1], None),
        ("freestanding", &[256, 1], None),
    ];
    for &(name, counts, expected) in examples {
        let path = format!("examples/{name}.vy");
        assert!(include_str!("../docs/library.md").contains(&format!("(../{path})")));
        let source = std::fs::read_to_string(&path).unwrap();
        let p = Program::load(&source).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(p.reports.len(), counts.len(), "{name}");
        for (report, count) in p.reports.iter().zip(counts) {
            assert!(
                report.contains(&format!(", {count} cases;")),
                "{name}: {report}"
            );
        }
        if let Some(output) = expected {
            assert_eq!(p.reference_output().unwrap(), output.as_bytes(), "{name}");
            let run = Command::new(env!("CARGO_BIN_EXE_veyra"))
                .args(["run", &path])
                .output()
                .unwrap();
            assert!(
                run.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            assert_eq!(run.stdout, output.as_bytes(), "{name}");
        } else {
            assert!(p.entry().is_err(), "{name}");
            backend::emit(&p, backend::Mode::Freestanding).unwrap();
        }
    }
}

#[cfg(unix)]
#[test]
fn lookup_matches_literals_across_docs_and_examples() {
    let output = Command::new("scripts/lookup")
        .arg("[U8; 2]")
        .output()
        .unwrap();
    assert!(output.status.success());
    let results = String::from_utf8(output.stdout).unwrap();
    assert!(results.contains("docs/library.md:"));
    assert!(results.contains("examples/packet.vy:"));
    for (term, code) in [("--unmatched-marker", 1), ("", 2)] {
        let output = Command::new("scripts/lookup").arg(term).output().unwrap();
        assert_eq!(output.status.code(), Some(code));
    }
}
