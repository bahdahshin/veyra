use std::{fmt::Write, fs, process::Command};
use veyra::{
    backend::{emit, Mode},
    Program,
};

#[test]
fn ring_offsets() {
    let mut script = String::from(
        "(set-logic QF_LIA)
        (declare-const x Int) (declare-const y Int)
        (assert (and (<= 0 x 4294967295) (<= 0 y 4294967295)))\n",
    );
    let mut answers = Vec::new();
    for n in 1..=256 {
        let src = format!(
            "fn read(b:[u8;{n}],x:u32,y:u32)->u8{{get(b,(x%{n}+y%{n})%{n})}}\nfn main()->u32{{0}}"
        );
        let program = Program::load(&src).unwrap();
        for mode in [Mode::Hosted, Mode::Freestanding] {
            let code = emit(&program, mode).unwrap();
            assert_eq!(code.matches("get_unchecked").count(), 1);
            let mut tail = code.as_str();
            for part in [
                "let v0=p0; let v1:u32={ let v8:u32={ let v6:u32={ let v2:u32=p1;",
                &format!("let v3:u32={n}u32; {{ if v3==0"),
                "v2 % v3 } }; let v7:u32={ let v4:u32=p2;",
                &format!("let v5:u32={n}u32; {{ if v5==0"),
                "v4 % v5 } }; v6.wrapping_add(v7)",
                &format!("let v9:u32={n}u32; {{ if v9==0"),
                &format!("v8 % v9 }} }}; if v1>={n}u32"),
                "unsafe { *v0.data.get_unchecked(v1 as usize) }",
            ] {
                tail = tail
                    .split_once(part)
                    .unwrap_or_else(|| panic!("missing {part} at {n}"))
                    .1;
            }
        }
        writeln!(
            script,
            "(push)
            (assert (let ((s (+ (mod x {n}) (mod y {n}))))
                (or (> s 4294967295)
                    (not (<= 0 (mod s {n})))
                    (>= (mod s {n}) {n})
                    (distinct (mod s {n}) (mod (+ x y) {n})))))
            (check-sat) (pop)"
        )
        .unwrap();
        answers.push("unsat");
    }
    // A missing final reduction, and an overflowing addition before reduction.
    script.push_str(
        "(push) (assert (>= (+ (mod x 3) (mod y 3)) 3))
        (check-sat) (pop)
        (assert (= x 4294967295)) (assert (= y 1))
        (assert (distinct (mod (mod (+ x y) 4294967296) 3) (mod (+ x y) 3)))
        (check-sat)",
    );
    answers.extend(["sat", "sat"]);
    let exe = std::env::current_exe().unwrap();
    let file = exe.with_extension("smt2");
    fs::write(&file, script).unwrap();
    let output = Command::new("z3").arg("-T:30").arg(&file).output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        answers
    );
}
