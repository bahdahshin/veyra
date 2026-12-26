use std::{fs, process::Command};

// These exact byte strings have the transfer functions in the SMT query.
// Reject any change, including an added relocation or an entry offset.
fn validate(disassembly: &str, symbol: &str, expected: &[u8]) {
    let entry = format!("0000000000000000 <vy_fn_{symbol}>:");
    let mut lines = disassembly.lines().skip_while(|line| *line != entry);
    assert_eq!(lines.next(), Some(entry.as_str()));
    let mut actual = Vec::new();
    for line in lines.take_while(|line| !line.trim().is_empty()) {
        let (addr, rest) = line.trim().split_once(':').unwrap();
        assert_eq!(usize::from_str_radix(addr, 16).unwrap(), actual.len());
        let mut instruction = rest
            .split_whitespace()
            .take_while(|s| s.len() == 2 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .peekable();
        assert!(
            instruction.peek().is_some(),
            "missing instruction bytes: {line}"
        );
        for hex in instruction {
            actual.push(u8::from_str_radix(hex, 16).unwrap());
        }
        assert!(!line.contains("R_X86_64"));
    }
    assert_eq!(actual, expected, "{symbol}");
}

#[test]
fn verify_object() {
    let exe = std::env::current_exe().unwrap();
    let tmp = exe.parent().unwrap();
    let src = tmp.join("fixture.vy");
    let obj = tmp.join("fixture.o");
    fs::write(
        &src,
        "fn affine(a:u32,b:u32)->u32{(a+b)*5+7}
                    fn step(x:u32)->u32{x*3+1}
                    fn twice(x:u32)->u32{step(step(x))}",
    )
    .unwrap();
    let status = Command::new("target/debug/veyra")
        .env_remove("VEYRA_RUSTC")
        .arg("object")
        .arg(&src)
        .arg("-o")
        .arg(&obj)
        .status()
        .unwrap();
    assert!(status.success());
    let dump = Command::new("objdump")
        .env("LC_ALL", "C")
        .arg("-drw")
        .arg(&obj)
        .output()
        .unwrap();
    assert!(dump.status.success());
    let text = String::from_utf8(dump.stdout).unwrap();
    validate(
        &text,
        "affine",
        &[0x01, 0xf7, 0x8d, 0x04, 0xbf, 0x83, 0xc0, 0x07, 0xc3],
    );
    validate(&text, "step", &[0x8d, 0x04, 0x7f, 0xff, 0xc0, 0xc3]);
    validate(&text, "twice", &[0x8d, 0x04, 0xff, 0x83, 0xc0, 0x04, 0xc3]);

    let query = tmp.join("refine.smt2");
    fs::write(
        &query,
        r#"
(set-logic QF_BV)
(declare-const rdi (_ BitVec 64))
(declare-const rsi (_ BitVec 64))
(define-fun low ((a (_ BitVec 64))) (_ BitVec 32) ((_ extract 31 0) a))
(define-fun x () (_ BitVec 32) (low rdi))
(define-fun y () (_ BitVec 32) (low rsi))
(define-fun step ((a (_ BitVec 32))) (_ BitVec 32)
  (bvadd (bvmul a #x00000003) #x00000001))
(define-fun affine () (_ BitVec 32)
  (bvadd (bvmul (bvadd x y) #x00000005) #x00000007))

; ADD EDI,ESI clears the destination's high 32 bits.
(define-fun sum () (_ BitVec 64) ((_ zero_extend 32) (bvadd x y)))
; LEA computes an effective address without loading memory.
(define-fun lea ((a (_ BitVec 64)) (shift (_ BitVec 64))) (_ BitVec 32)
  (low (bvadd a (bvshl a shift))))
(define-fun m1 () (_ BitVec 32) (bvadd (lea sum (_ bv2 64)) #x00000007))
(define-fun m2 () (_ BitVec 32) (bvadd (lea rdi (_ bv1 64)) #x00000001))
(define-fun m3 () (_ BitVec 32) (bvadd (lea rdi (_ bv3 64)) #x00000004))

(push)
(assert (and (= x #xffffffff) (= y #x00000001)))
(check-sat)
(pop)
(push)
(assert (or (distinct m1 affine) (distinct m2 (step x))
            (distinct m3 (step (step x)))))
(check-sat)
(pop)
; Wrong scale and wrong increment must have counterexamples.
(push)
(assert (distinct (bvadd (lea sum (_ bv1 64)) #x00000007) affine))
(check-sat)
(pop)
(assert (distinct (bvadd (lea rdi (_ bv3 64)) #x00000003) (step (step x))))
(check-sat)
"#,
    )
    .unwrap();
    let answer = Command::new("z3")
        .arg("-T:30")
        .arg(&query)
        .output()
        .unwrap();
    assert!(answer.status.success());
    assert_eq!(
        String::from_utf8(answer.stdout).unwrap().trim(),
        "sat\nunsat\nsat\nsat"
    );
}
