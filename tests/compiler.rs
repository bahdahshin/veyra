use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use veyra::{
    backend::{emit, Mode},
    parse, typecheck, verify, Program, VERSION,
};

fn accepts(source: &str) -> Program {
    Program::load(source).unwrap_or_else(|e| panic!("{source}\n{e}"))
}
fn rejects(source: &str, needle: &str) {
    let error = Program::load(source).unwrap_err().to_string();
    assert!(
        error.contains(needle),
        "expected {needle:?} in {error:?}\n{source}"
    );
}
#[test]
fn version() {
    assert_eq!(VERSION, "0.0.1");
}
#[test]
fn buffer_and_higher_order() {
    let p = accepts(include_str!("../examples/buffer.vy"));
    assert!(p.reports[0].contains("256 cases"));
    assert!(p.reports[1].contains("4 cases"));
    assert_eq!(p.reference_output().unwrap(), b"31\n");
}
#[test]
fn complete_byte_pair_domain() {
    let p = accepts(include_str!("../examples/arithmetic.vy"));
    assert!(p.reports[0].contains("65536 cases"));
    assert_eq!(p.reference_output().unwrap(), b"1\n");
}
#[test]
fn changed_definition_invalidates_proof() {
    let s = "fn id(x:u8)->u8 {x} proof identity(x:u8) {id(x)==x}";
    accepts(s);
    rejects(&s.replace("{x}", "{x+1u8}"), "counterexample");
}
#[test]
fn proof_last_case_counterexample() {
    rejects("proof wrong(x:u8) {x<255u8}", "x=255");
}
#[test]
fn zero_binder_proof() {
    assert!(accepts("proof p(){true}").reports[0].contains("1 cases"));
    rejects("proof p(){false}", "false");
}
#[test]
fn proof_traps_are_failures() {
    rejects("proof p(x:u8){1u8/x==1u8}", "division by zero");
    rejects("proof p(x:u8){get([1u8],1u32)==x}", "out of bounds");
}
#[test]
fn proof_domains_never_sampled() {
    rejects("proof p(a:u8,b:u8,c:u8){true}", "exceeds 65536");
    rejects("proof p(a:u32){a==a}", "complete bool and u8");
    rejects("proof p(a:[u8;2]){true}", "complete bool and u8");
}
#[test]
fn no_axioms_or_runtime_proof_values() {
    rejects("proof p(){admit}", "unknown name");
    rejects("proof p(){true} fn main()->u32{p()}", "unknown name");
}
#[test]
fn arithmetic_semantics() {
    accepts("proof p(){255u8+1u8==0u8 && 0u8-1u8==255u8 && 255u8*255u8==1u8}");
    assert_eq!(
        accepts("fn main()->u32{4294967295u32+2u32}")
            .reference_output()
            .unwrap(),
        b"1\n"
    );
    assert_eq!(
        accepts("fn main()->u32{2u32+3u32*4u32}")
            .reference_output()
            .unwrap(),
        b"14\n"
    );
}
#[test]
fn short_circuit_and_conditionals() {
    accepts("proof p(){true || 1u8/0u8==0u8}");
    assert_eq!(
        accepts("fn main()->u32{if false && 1u32/0u32==0u32{1u32}else{2u32}}")
            .reference_output()
            .unwrap(),
        b"2\n"
    );
    assert_eq!(
        accepts("fn main()->u32{if true{7u32}else{1u32/0u32}}")
            .reference_output()
            .unwrap(),
        b"7\n"
    );
}
#[test]
fn type_errors() {
    for (s, n) in [
        ("fn f()->u8{1u32}", "expected u8"),
        ("fn f()->u8{1u8+1u32}", "expected u8"),
        ("fn f()->u32{if 1u32{1u32}else{2u32}}", "expected bool"),
        ("fn f()->u32{if true{1u32}else{2u8}}", "expected u32"),
        ("fn f()->bool{[1u8]==[1u8]}", "scalar"),
        ("fn f()->bool{true<false}", "unsigned"),
        ("fn f()->u32{1u32(2u32)}", "non-function"),
        ("fn f(x:u8)->u8{x} fn g()->u8{f()}", "number of arguments"),
        (
            "fn id(x:u32)->u32{x} fn apply(f:fn(u8)->u8)->u8{f(1u8)} fn bad()->u8{apply(id)}",
            "expected fn",
        ),
        ("fn f()->u8{get([1u8],0u8)}", "expected u32"),
        ("fn f()->u8{get(1u8,0u32)}", "byte buffer"),
        ("fn f()->u8{get([1u8])}", "expects"),
    ] {
        rejects(s, n);
    }
}
#[test]
fn no_recursion_or_forward_references() {
    rejects("fn f()->u32{f()}", "unknown name");
    rejects("fn f()->u32{g()} fn g()->u32{0u32}", "unknown name");
}
#[test]
fn no_duplicate_or_shadowed_names() {
    for s in [
        "fn f(x:u8,x:u8)->u8{x}",
        "fn f()->u8{0u8} fn f()->u8{0u8}",
        "fn f()->u8{let x=0u8;let x=1u8;x}",
    ] {
        rejects(s, "duplicate");
    }
}
#[test]
fn buffers_by_value() {
    accepts("fn data()->[u8;2]{[2u8,3u8]} proof p(){get(data(),1u32)==3u8}");
    let p = accepts("fn main()->u32{let x=get([1u8],1u32);0u32}");
    assert!(p
        .reference_output()
        .unwrap_err()
        .message
        .contains("out of bounds"));
}
#[test]
fn malformed_literals_and_syntax() {
    for s in [
        "fn f()->u8{256u8}",
        "fn f()->u32{4294967296}",
        "fn f()->u32{@}",
        "fn f()->u32{",
        "fn f()->[u8;0]{[1u8]}",
        "fn f()->u32{let x=1u32 x}",
        "fn f()->u32{1u32};",
    ] {
        assert!(Program::load(s).is_err(), "{s}");
    }
}
#[test]
fn expression_chain_binary_boundary() {
    let temp = Temp::new();
    let file = temp.0.join("chain.vy");
    for count in [255, 256] {
        fs::write(&file, format!("fn main()->u32{{0{}}}", "+1".repeat(count))).unwrap();
        let output = cli(&["eval", path(&file)]);
        ok(&output);
        assert_eq!(output.stdout, format!("{count}\n").as_bytes());
    }
    let prefix = format!("fn main()->u32{{0{}", "+1".repeat(256));
    let incomplete = parse(&prefix).unwrap_err();
    assert_eq!(incomplete.message, "expected '}', got '<eof>'");

    let error = parse(&format!("{prefix}-1}}")).unwrap_err();
    assert_eq!(error.message, "expression chain exceeds 256 operations");
    assert_eq!(error.token.text, "-");
    assert_eq!(error.token.column, prefix.len() + 1);
}
#[test]
fn expression_chain_calls_share_the_binary_limit() {
    // Check call syntax independently of whether the result is callable.
    for count in [255, 256] {
        parse(&format!("fn g()->u32{{f{}}}", "()".repeat(count))).unwrap();
    }
    let error = parse(&format!("fn g()->u32{{f{}}}", "()".repeat(257))).unwrap_err();
    assert_eq!(error.message, "expression chain exceeds 256 operations");
    assert_eq!(error.token.text, "(");
    assert_eq!(error.token.column, "fn g()->u32{f".len() + 2 * 256 + 1);

    let prefix = format!("fn g()->u32{{f(){}", "+1".repeat(255));
    parse(&format!("{prefix}}}")).unwrap();
    let error = parse(&format!("{prefix}+1}}")).unwrap_err();
    assert_eq!(error.message, "expression chain exceeds 256 operations");
    assert_eq!(error.token.text, "+");
}
#[test]
fn expression_chain_ends_at_lower_precedence() {
    // The final + belongs to the outer chain, after 256 multiplications.
    parse(&format!("fn main()->u32{{0+1{}+2}}", "*1".repeat(256))).unwrap();
}
#[test]
fn budget_failure_never_verifies() {
    let mut d = parse("proof p(x:u8){x==x}").unwrap();
    typecheck(&mut d).unwrap();
    assert!(verify(&d, 1)
        .unwrap_err()
        .message
        .contains("budget exhausted"));
}
#[test]
fn purity_blocks_hidden_and_higher_order_output() {
    for s in [
        "proof p(){print(\"leak\")==print(\"leak\")}",
        "proof p(){if false{print(\"leak\")}else{true}}",
        "fn f()->u32{let x=print(\"leak\");0u32}",
        "fn main()->u32{let x=print(\"leak\");0u32}",
    ] {
        rejects(s, "pure");
    }
    for s in [
        "fn main()->unit{print(\"leak\")} proof p(){main()==main()}",
        "fn main()->unit{print(\"leak\")} fn f()->u32{let x=main;0u32}",
    ] {
        rejects(s, "unknown name");
    }
}
#[test]
fn output_entry_shape() {
    for s in [
        "fn f()->unit{print(\"x\")}",
        "fn main(x:u8)->unit{print(\"x\")}",
        "fn main()->unit{let x=1u32;print(\"x\")}",
        "fn main()->unit{if true{print(\"x\")}else{print(\"y\")}}",
    ] {
        rejects(s, "unit is reserved");
    }
}
#[test]
fn invalid_string_forms() {
    for s in [
        "fn main()->unit{print(1u32)}",
        "fn main()->unit{print(\"x\",\"y\")}",
        r#"fn main()->unit{print("bad\q")}"#,
        r#"fn main()->unit{print("\ud800")}"#,
        "fn main()->unit{print(\"unterminated)}",
    ] {
        assert!(Program::load(s).is_err(), "{s}");
    }
}
#[test]
fn backend_erases_proofs_and_rejects_hosted_output_in_objects() {
    let p = accepts("fn id(x:u8)->u8{x} proof p(x:u8){id(x)==x}");
    let code = emit(&p, Mode::Freestanding).unwrap();
    assert!(code.contains("#![no_std]"));
    assert!(!code.contains("verified"));
    assert!(!code.contains("fn vy_fn_p"));
    let p = accepts("fn main()->unit{print(\"text\")}");
    assert!(emit(&p, Mode::Freestanding)
        .unwrap_err()
        .message
        .contains("hosted output"));
}

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "veyra-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_veyra"))
        .args(args)
        .output()
        .unwrap()
}
fn text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into()
}
fn ok(o: &Output) {
    assert!(o.status.success(), "{}", text(o));
}
fn path(p: &Path) -> &str {
    p.to_str().unwrap()
}
fn rustc() -> std::ffi::OsString {
    std::env::var_os("VEYRA_RUSTC")
        .or_else(|| std::env::var_os("RUSTC"))
        .unwrap_or_else(|| "rustc".into())
}
#[test]
fn cli_usage_and_errors() {
    assert_eq!(cli(&["--version"]).stdout, b"Veyra 0.0.1\n");
    assert!(!cli(&["check", "/nonexistent/veyra.vy"]).status.success());
    assert!(!cli(&["unknown", "x"]).status.success());
}
#[test]
fn diagnostics_are_actionable() {
    let t = Temp::new();
    let p = t.0.join("bad.vy");
    fs::write(&p, "fn main()->u32 {1u8+1u32}").unwrap();
    let o = cli(&["check", path(&p)]);
    assert!(!o.status.success());
    let e = text(&o);
    assert!(e.contains("bad.vy:1:"));
    assert!(e.contains('^'));
    assert!(e.contains("help:"));
    assert!(e.contains("expected u8, got u32"));
}
#[test]
fn check_never_runs_output_and_distinguishes_claims() {
    let t = Temp::new();
    let p = t.0.join("main.vy");
    fs::write(&p, "fn main()->unit{print(\"SENTINEL\")}").unwrap();
    let o = cli(&["check", path(&p)]);
    ok(&o);
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(!s.contains("SENTINEL"));
    assert!(s.contains("not automatically verified"));
    assert!(s.contains("No proof declarations"));
}
#[test]
fn failed_verification_emits_nothing() {
    let t = Temp::new();
    let p = t.0.join("bad.vy");
    fs::write(&p, "fn main()->unit{print(\"LEAK\")} proof p(){false}").unwrap();
    for cmd in ["check", "run", "eval", "build", "object", "emit-rust"] {
        let out = t.0.join(format!("{cmd}.out"));
        let mut args = vec![cmd, path(&p)];
        if matches!(cmd, "build" | "object" | "emit-rust") {
            args.extend(["-o", path(&out)]);
        }
        let result = cli(&args);
        assert!(!result.status.success(), "{cmd}");
        assert!(result.stdout.is_empty());
        assert!(!out.exists());
    }
}
#[test]
fn preserve_source_and_previous_artifact_on_failure() {
    let t = Temp::new();
    let p = t.0.join("test.vy");
    let s = "fn main()->u32{0u32}";
    fs::write(&p, s).unwrap();
    assert!(!cli(&["emit-rust", path(&p), "-o", path(&p)])
        .status
        .success());
    assert_eq!(fs::read_to_string(&p).unwrap(), s);
    let out = t.0.join("old");
    fs::write(&out, b"previous good build").unwrap();
    fs::write(&p, "proof p(){false} fn main()->u32{0u32}").unwrap();
    assert!(!cli(&["build", path(&p), "-o", path(&out)]).status.success());
    assert_eq!(fs::read(&out).unwrap(), b"previous good build");
}
#[test]
fn missing_rustc_is_reported_without_installing() {
    let t = Temp::new();
    let p = t.0.join("test.vy");
    fs::write(&p, "fn main()->u32{0u32}").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_veyra"))
        .env("VEYRA_RUSTC", t.0.join("missing-rustc"))
        .args(["build", path(&p), "-o", path(&t.0.join("out"))])
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(text(&o).contains("no install is attempted"));
}
#[test]
fn native_codegen_matches_reference() {
    let mut sources = vec![
        include_str!("../examples/buffer.vy").to_string(),
        include_str!("../examples/arithmetic.vy").to_string(),
    ];
    let mut seed = 42u64;
    for op in ["+", "-", "*", "/", "%", "<", ">", "<=", ">=", "==", "!="] {
        for _ in 0..3 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let a = (seed >> 32) as u32;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let b = ((seed >> 32) as u32) | 1;
            let expr = if matches!(op, "+" | "-" | "*" | "/" | "%") {
                format!("{a}u32{op}{b}u32")
            } else {
                format!("if {a}u32{op}{b}u32{{1u32}}else{{0u32}}")
            };
            sources.push(format!("fn main()->u32{{{expr}}}"));
        }
    }
    sources.extend([
        "fn main()->u32{if true||1u8/0u8==0u8{7u32}else{0u32}}",
        "fn main()->u32{if false&&1u8/0u8==0u8{7u32}else{8u32}}",
        "fn data()->[u8;2]{[1u8,2u8]} fn main()->u32{if get(data(),1u32)==2u8{2u32}else{0u32}}",
        "fn inc(x:u8)->u8{x+1u8} fn choose()->fn(u8)->u8{inc} fn main()->u32{if choose()(255u8)==0u8{1u32}else{0u32}}",
        "fn id(x:u8)->u8{x} fn inc(x:u8)->u8{x+1u8} fn choose(x:bool)->fn(u8)->u8{if x{id}else{inc}} fn main()->u32{if choose(false)(4u8)==5u8{5u32}else{0u32}}",
    ].map(str::to_string));
    let t = Temp::new();
    let p = t.0.join("source.vy");
    let bin = t.0.join("native");
    for s in sources {
        let reference = accepts(&s).reference_output().unwrap();
        fs::write(&p, &s).unwrap();
        let build = cli(&["build", path(&p), "-o", path(&bin)]);
        assert!(build.status.success(), "{s}\n{}", text(&build));
        let output = Command::new(&bin).output().unwrap();
        ok(&output);
        assert_eq!(output.stdout, reference, "{s}");
        assert!(output.stderr.is_empty());
    }
}
#[test]
fn native_traps_retain_bounds_and_zero_checks() {
    let t = Temp::new();
    let p = t.0.join("source.vy");
    let bin = t.0.join("native");
    for (body, expected) in [
        ("let x=get([1u8],1u32);0u32", "out of bounds"),
        ("1u32/0u32", "division by zero"),
        ("1u32%0u32", "division by zero"),
    ] {
        fs::write(&p, format!("fn main()->u32{{{body}}}")).unwrap();
        ok(&cli(&["build", path(&p), "-o", path(&bin)]));
        let out = Command::new(&bin).output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(text(&out).contains(expected));
    }
}
#[test]
fn string_output_is_general_and_exact() {
    let t = Temp::new();
    let p = t.0.join("source.vy");
    let bin = t.0.join("native");
    for s in [
        "",
        r#"quote: \" slash: \\ newline: \n nul: \u0000"#,
        "100% // literal comment",
        r#"Unicode: \u03bb \ud83d\ude00"#,
    ] {
        let source = format!("fn main()->unit{{print(\"{s}\")}}");
        let expected = accepts(&source).reference_output().unwrap();
        fs::write(&p, &source).unwrap();
        ok(&cli(&["build", path(&p), "-o", path(&bin)]));
        let out = Command::new(&bin).output().unwrap();
        ok(&out);
        assert_eq!(out.stdout, expected);
    }
}
#[test]
fn run_executes_native_code() {
    let t = Temp::new();
    let p = t.0.join("source.vy");
    fs::write(&p, "fn main()->u32{42u32}").unwrap();
    let result = cli(&["run", path(&p)]);
    ok(&result);
    assert_eq!(result.stdout, b"42\n");
}

// These tests link freestanding objects into real executables. Linux/x86_64 is
// the only raw-entry ABI exercised; other targets need their own entry harness.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn bare_harness(object: &Path, out: &Path, body: &str) {
    let source = out.with_extension("rs");
    let code = format!(
        r#"#![no_std]
#![no_main]
core::arch::global_asm!(".global _start\n_start:\n and rsp, -16\n call kernel_entry");
extern "C" {{ fn vy_fn_kernel_value()->u32; fn vy_fn_divide(a:u32,b:u32)->u32; fn vy_fn_read_byte(i:u32)->u8; }}
fn exit(code:u64)->! {{ unsafe {{core::arch::asm!("syscall",in("rax")60u64,in("rdi")code,options(noreturn))}} }}
#[no_mangle] pub extern "C" fn veyra_trap(_line:u32,_column:u32)->! {{exit(77)}}
#[panic_handler] fn panic(_info:&core::panic::PanicInfo)->! {{exit(99)}}
#[no_mangle] pub extern "C" fn kernel_entry()->! {{ {body} }}
"#
    );
    fs::write(&source, code).unwrap();
    let output = Command::new(rustc())
        .args([
            "--edition=2021",
            "--crate-name=freestanding_harness",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "-C",
            "relocation-model=static",
            "-C",
            "no-redzone=yes",
            "-C",
            "link-arg=-nostdlib",
            "-C",
            "link-arg=-static",
            "-C",
        ])
        .arg(format!("link-arg={}", object.display()))
        .arg(&source)
        .arg("-o")
        .arg(out)
        .output()
        .unwrap();
    ok(&output);
}
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn freestanding_objects_link_without_hosted_runtime() {
    let t = Temp::new();
    let p = t.0.join("library.vy");
    let obj = t.0.join("library.o");
    let bin = t.0.join("bare");
    fs::write(&p, include_str!("../examples/freestanding.vy")).unwrap();
    ok(&cli(&["object", path(&p), "-o", path(&obj)]));
    // A successful -nostdlib static link demonstrates that these library paths
    // require no libc, allocator, Rust std, or Python runtime.
    bare_harness(
        &obj,
        &bin,
        "let result=unsafe{vy_fn_kernel_value()}; exit(if result==42{0}else{1})",
    );
    let result = Command::new(&bin).output().unwrap();
    ok(&result);
    assert!(result.stdout.is_empty());
    assert!(result.stderr.is_empty());
    let bytes = fs::read(&bin).unwrap();
    assert_eq!(&bytes[..4], b"\x7fELF");
    // Verify ELF program headers directly: PT_INTERP is absent (no dynamic loader).
    let u16at = |n| u16::from_le_bytes(bytes[n..n + 2].try_into().unwrap()) as usize;
    let phoff = u64::from_le_bytes(bytes[32..40].try_into().unwrap()) as usize;
    for i in 0..u16at(56) {
        let pos = phoff + i * u16at(54);
        assert_ne!(
            u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()),
            3
        );
    }
}
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn freestanding_traps_keep_source_checks() {
    let t = Temp::new();
    let p = t.0.join("library.vy");
    let obj = t.0.join("library.o");
    let bin = t.0.join("bare");
    fs::write(&p, include_str!("../examples/freestanding.vy")).unwrap();
    ok(&cli(&["object", path(&p), "-o", path(&obj)]));
    for body in [
        "unsafe{vy_fn_divide(1,0)}; exit(1)",
        "unsafe{vy_fn_read_byte(4)}; exit(1)",
    ] {
        bare_harness(&obj, &bin, body);
        assert_eq!(Command::new(&bin).status().unwrap().code(), Some(77));
    }
}
#[test]
fn objects_reject_output_and_false_proofs_before_publication() {
    let t = Temp::new();
    let p = t.0.join("library.vy");
    let obj = t.0.join("library.o");
    fs::write(&p, "fn main()->unit{print(\"x\")}").unwrap();
    let out = cli(&["object", path(&p), "-o", path(&obj)]);
    assert!(!out.status.success());
    assert!(text(&out).contains("hosted output"));
    assert!(!obj.exists());
    fs::write(&p, "fn f(x:u8)->u8{x+1u8} proof p(x:u8){f(x)==x}").unwrap();
    let out = cli(&["object", path(&p), "-o", path(&obj)]);
    assert!(!out.status.success());
    assert!(text(&out).contains("counterexample"));
    assert!(!obj.exists());
}
