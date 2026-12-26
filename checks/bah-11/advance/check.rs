use veyra::{
    backend::{emit, Mode},
    Expr,
    Kind::*,
    Program,
};
fn count(e: &Expr) -> Option<usize> {
    let mut sum = 0usize;
    let mut add = |n: usize| {
        sum = sum.checked_add(n)?;
        Some(())
    };
    match &e.kind {
        Literal(..) | Print(..) | Name(..) => {}
        Not(a) => add(count(a)?)?,
        Let(_, a, b) => {
            add(1)?;
            add(count(a)?)?;
            add(count(b)?)?;
        }
        Buffer(xs) => {
            add(xs.len())?;
            for x in xs {
                add(count(x)?)?;
            }
        }
        If(a, b, c) => {
            for t in [a, b, c] {
                add(count(t)?)?;
            }
        }
        Binary(op, a, b) => {
            if !matches!(op.as_str(), "&&" | "||") {
                add(2)?;
            }
            add(count(a)?)?;
            add(count(b)?)?;
        }
        Call(f, args) => {
            if !matches!(&f.kind,Name(s) if s=="get") {
                add(1)?;
            }
            add(count(f)?)?;
            add(args.len())?;
            for a in args {
                add(count(a)?)?;
            }
        }
    }
    Some(sum)
}
fn main() {
    let mut src = String::from("proof gone(){1==1} fn f(x:u8)->u8{x+1u8} fn main()->u32{");
    for n in 0..256 {
        src.push_str(&format!("let v{n}=f(get([1u8,2u8],1));"));
    }
    src.push_str("if !(v0==v255 && false)||false{1}else{2}}");
    let p = Program::load(&src).unwrap();
    let demand = |start| {
        p.defs
            .iter()
            .filter(|d| !d.proof)
            .try_fold(start, |s: usize, d| s.checked_add(count(&d.body)?))
    };
    assert_eq!(demand(usize::MAX), None);
    for m in [Mode::Hosted, Mode::Freestanding] {
        let s = emit(&p, m).unwrap();
        let mut ids = s
            .split("let v")
            .skip(1)
            .map(|t| {
                t.split([':', '='])
                    .next()
                    .unwrap()
                    .parse::<usize>()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        ids.sort_unstable();
        assert_eq!(ids, (0..demand(0).unwrap()).collect::<Vec<_>>());
    }
}
