use veyra::{parse, typecheck, Kind, Type};

fn check(source: &str, expect: bool) -> Option<veyra::Expr> {
    let mut defs = parse(source).unwrap_or_else(|e| panic!("{source}: {e}"));
    let result = typecheck(&mut defs);
    assert_eq!(result.is_ok(), expect, "{source}: {result:?}");
    result.ok().map(|_| defs.pop().unwrap().body.clone())
}

#[test]
fn operator_derivations() {
    use Type::*;
    let types = [
        U8,
        U32,
        Bool,
        Buffer(1),
        Buffer(2),
        Fn(vec![U8], Box::new(Bool)),
    ];
    let mut accepted = 0;
    for l in &types {
        for r in &types {
            for op in [
                "+", "-", "*", "/", "%", "<", "<=", ">", ">=", "==", "!=", "&&", "||",
            ] {
                let legal = l == r
                    && match l {
                        U8 | U32 => !matches!(op, "&&" | "||"),
                        Bool => matches!(op, "==" | "!=" | "&&" | "||"),
                        _ => false,
                    };
                let result = if matches!(op, "+" | "-" | "*" | "/" | "%") {
                    l
                } else {
                    &Bool
                };
                for ret in &types {
                    let src = format!("fn test(a:{l},b:{r})->{ret}{{a {op} b}}");
                    if let Some(expr) = check(&src, legal && result == ret) {
                        accepted += 1;
                        assert_eq!(expr.ty.as_ref(), Some(ret));
                        let Kind::Binary(_, a, b) = &expr.kind else {
                            panic!("lost operator")
                        };
                        assert_eq!(a.ty.as_ref(), Some(l));
                        assert_eq!(b.ty.as_ref(), Some(r));
                    }
                }
            }
            for ret in &types {
                let src = format!("fn choose(f:bool,a:{l},b:{r})->{ret}{{if f {{a}} else {{b}}}}");
                if let Some(expr) = check(&src, l == r && r == ret) {
                    let Kind::If(c, a, b) = &expr.kind else {
                        panic!("lost branch")
                    };
                    assert_eq!(c.ty, Some(Bool));
                    for e in [a.as_ref(), b.as_ref(), &expr] {
                        assert_eq!(e.ty.as_ref(), Some(ret));
                    }
                }
                let src = format!("fn apply(f:fn({l})->{ret},x:{r})->{ret}{{f(x)}}");
                if let Some(expr) = check(&src, l == r) {
                    let Kind::Call(f, args) = &expr.kind else {
                        panic!("lost call")
                    };
                    assert_eq!(expr.ty.as_ref(), Some(ret));
                    assert_eq!(f.ty, Some(Fn(vec![l.clone()], Box::new(ret.clone()))));
                    assert_eq!(args[0].ty.as_ref(), Some(r));
                }
            }
        }
    }
    assert_eq!(accepted, 26); // 11 integer operations at two widths, 4 Boolean
}
