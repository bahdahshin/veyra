//! Deterministic grammar-directed generators. Every failure prints a seed.
use std::{fs, process::Command};
use veyra::{parse, Program};

const PRELUDE: &str = "
fn inc(x:u32)->u32 {x+1}
fn twice(x:u32)->u32 {x*2}
fn choose(c:bool)->fn(u32)->u32 {if c {inc} else {twice}}
fn compose(f:fn(u32)->u32,g:fn(u32)->u32,x:u32)->u32 {f(g(x))}
";

struct Gen(u32);
impl Gen {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0
    }

    // Pair each generated derivation with its independently computed meaning.
    fn number(&mut self, depth: u8) -> (String, u32) {
        if depth == 0 {
            let n = self.next();
            return (format!("{n}u32"), n);
        }
        let production = self.next() >> 29;
        let (a, x) = self.number(depth - 1);
        let (b, y) = self.number(depth - 1);
        match production {
            0 => (format!("({a}+{b})"), x.wrapping_add(y)),
            1 => (format!("({a}-{b})"), x.wrapping_sub(y)),
            2 => (format!("({a}*{b})"), x.wrapping_mul(y)),
            3 => (format!("({a}/({b}%13+1))"), x / (y % 13 + 1)),
            4 => (format!("(if {a}<{b} {{{a}}} else {{{b}}})"), x.min(y)),
            5 => (
                format!("compose(inc,twice,{a})"),
                x.wrapping_mul(2).wrapping_add(1),
            ),
            6 => (
                format!("compose(twice,inc,{b})"),
                y.wrapping_add(1).wrapping_mul(2),
            ),
            _ => (
                format!("choose({a}=={b})({a})"),
                if x == y {
                    x.wrapping_add(1)
                } else {
                    x.wrapping_mul(2)
                },
            ),
        }
    }
}

#[test]
fn typed_grammar_and_negative_mutations() {
    for seed in 0..256 {
        let (expr, n) = Gen(seed).number(3);
        let src = format!("{PRELUDE}fn main()->u32{{{expr}}}");
        let p = Program::load(&src).unwrap_or_else(|e| panic!("seed {seed}: {e}\n{src}"));
        assert_eq!(
            p.reference_output().unwrap(),
            format!("{n}\n").as_bytes(),
            "seed {seed}: {src}"
        );
        // Insert at an arbitrary boundary in the ASCII grammar. These
        // characters never combine with neighbors into a legal token.
        let pos = Gen(seed).next() as usize % (src.len() + 1);
        for bad in ['@', 'π', '\0', '"'] {
            let mut malformed = src.clone();
            malformed.insert(pos, bad);
            assert!(parse(&malformed).is_err(), "seed {seed}: {malformed:?}");
        }
        assert!(parse(&src[..src.len() - 1]).is_err());
        let wrong = src.replace("main()->u32", "main()->bool");
        assert!(parse(&wrong).is_ok());
        assert!(Program::load(&wrong).is_err(), "seed {seed}");
    }
}

#[test]
fn native_and_reference_agree_with_each_generated_answer() {
    // Batch comparisons into one binary. Every case returns zero on success
    // and a distinct small positive integer on mismatch. No sum can wrap.
    let mut src = PRELUDE.to_owned();
    let mut checks = Vec::new();
    for seed in 0..32 {
        let (expr, n) = Gen(seed).number(3);
        src.push_str(&format!("fn case{seed}()->u32{{{expr}}}\n"));
        checks.push(format!(
            "(if case{seed}()=={n} {{0}} else {{{}}})",
            seed + 1
        ));
    }
    src.push_str(&format!("fn main()->u32{{{}}}", checks.join("+")));
    let expected = Program::load(&src).unwrap().reference_output().unwrap();
    assert_eq!(expected, b"0\n");
    let dir = std::env::temp_dir().join(format!("veyra-generated-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("suite.vy");
    fs::write(&path, &src).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_veyra"))
        .arg("run")
        .arg(&path)
        .output()
        .unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, expected, "{src}");
}
