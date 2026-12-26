//! Exercise the installed CLI stack policy, never a larger test-only stack.
use std::process::Command;

fn check(body: &str, extra: &[&str], error: Option<&str>) {
    let path = std::env::temp_dir().join(format!("veyra-depth-{}.vy", std::process::id()));
    std::fs::write(&path, format!("fn f()->u32{{{body}}}")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_veyra"))
        .arg("check")
        .arg(&path)
        .args(extra)
        .env("RUST_MIN_STACK", "2097152")
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(i32::from(error.is_some())),
        "{stderr}"
    );
    if let Some(message) = error {
        assert!(stderr.contains(message), "{stderr}");
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn cli_reaches_depth_guard_in_debug_and_release() {
    // Grouping resets the parser chain counter without adding AST nodes.
    let chain = "+1".repeat(256);
    let body = format!("((0{chain}){chain}){chain}");
    for args in [&[][..], &["--proof-json"][..]] {
        check(&body, args, None);
        check(
            &format!("({body})+1"),
            args,
            Some("typechecking depth limit"),
        );
        let nested = format!("{}0{}", "(".repeat(256), ")".repeat(256));
        check(&nested, args, Some("source nesting limit"));
    }
}
