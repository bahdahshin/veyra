use std::collections::BTreeSet;
use veyra::{
    backend::{emit, Mode},
    Expr, Kind, Program,
};

fn demand(e: &Expr) -> usize {
    match &e.kind {
        Kind::Name(_) | Kind::Literal(..) | Kind::Print(_) => 0,
        Kind::Buffer(xs) => xs.iter().map(|x| 1 + demand(x)).sum(),
        Kind::Not(x) => demand(x),
        Kind::Let(_, v, b) => 1 + demand(v) + demand(b),
        Kind::If(c, y, n) => demand(c) + demand(y) + demand(n),
        Kind::Binary(op, l, r) => {
            let direct = if matches!(op.as_str(), "&&" | "||") {
                0
            } else {
                2
            };
            direct + demand(l) + demand(r)
        }
        Kind::Call(f, args) => {
            if matches!(&f.kind,Kind::Name(n) if n=="get") {
                2 + demand(&args[0]) + demand(&args[1])
            } else {
                1 + demand(f) + args.iter().map(|arg| 1 + demand(arg)).sum::<usize>()
            }
        }
    }
}

fn fixture(prefix: char, count: usize) -> Program {
    let mut s = format!("fn bump({prefix}0:u8)->u8{{{prefix}0+1u8}}\n");
    s.push_str(&format!("fn select({prefix}0:u8, p0:bool)->u8{{\n"));
    for i in 1..=count {
        let prev = i - 1;
        s.push_str(&format!(
            "let {prefix}{i}=if !p0 || p0 && {prefix}{prev}==0u8 {{
              bump({prefix}{prev})
            }} else {{get([{prefix}{prev}, {prefix}0],1)}};\n"
        ));
    }
    s.push_str(&format!("let r={prefix}{count}; r}}\n"));
    s.push_str(
        "proof erased(x:u8){bump(x)!=x}\nfn main()->u32{if select(1u8,false)==0u8 {7} else {9}}",
    );
    Program::load(&s).unwrap()
}

#[test]
fn every_binding_depth() {
    // 0 through 255 generated bindings plus the fixed final binding.
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            for count in 0..=255 {
                let collision = fixture('v', count);
                let ordinary = fixture('z', count);
                let expected: usize = collision
                    .defs
                    .iter()
                    .filter(|d| !d.proof)
                    .map(|d| demand(&d.body))
                    .sum();
                for mode in [Mode::Hosted, Mode::Freestanding] {
                    let code = emit(&collision, mode).unwrap();
                    assert_eq!(code, emit(&ordinary, mode).unwrap());
                    let mut seen = BTreeSet::new();
                    for item in code.split("let v").skip(1) {
                        let (index, _) = item.split_once([':', '=']).unwrap();
                        assert!(seen.insert(index.parse::<usize>().unwrap()));
                    }
                    assert!(seen.into_iter().eq(0..expected));
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
