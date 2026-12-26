use veyra::{parse, typecheck, verify, Evaluator, Kind, Type, Value, Values};
fn main() {
    let mut binds = String::new();
    let mut last = String::from("x");
    for n in 0..=257u64 {
        let s = format!(
            "// λ\nfn step(x:u8)->u8{{{binds}{last}}}\nproof ok(x:u8){{step(x)==x+{}u8}}",
            n % 256
        );
        if n > 256 {
            assert!(parse(&s).is_err());
            break;
        }
        let mut defs = parse(&s).unwrap();
        typecheck(&mut defs).unwrap();
        let mut node = &defs[0].body;
        for i in 0..n {
            assert_eq!(node.ty, Some(Type::U8));
            assert_eq!(node.token.line, 2);
            let Kind::Let(name, val, body) = &node.kind else {
                panic!()
            };
            assert_eq!(name, &format!("x{i}"));
            assert_eq!(val.ty, Some(Type::U8));
            node = body;
        }
        assert!(matches!(&node.kind,Kind::Name(s) if *s==last));
        let mut ev = Evaluator::new(&defs);
        let cost = 1 + 4 * n;
        ev.limit = cost;
        let env = Values::from([("x".into(), Value::Scalar(255))]);
        let Value::Scalar(r) = ev.eval(&defs[0].body, &env, 0).unwrap() else {
            panic!()
        };
        assert_eq!(r, (255 + n) % 256);
        assert_eq!(ev.steps, cost);
        // Equality, call, callee, argument and the three nodes of x+n.
        assert!(verify(&defs, cost + 7).unwrap()[0].contains("256 cases"));
        let e = verify(&defs, cost + 6).unwrap_err();
        assert!(e
            .message
            .contains("failed at {x=0}: evaluation budget exhausted"));
        binds.push_str(&format!("let x{n}={last}+1u8;"));
        last = format!("x{n}");
    }
    let trap = parse("proof t(x:u8,b:bool){if b{let y=x-3u8;y/y==1u8}else{true}}").unwrap();
    assert!(verify(&trap, 100)
        .unwrap_err()
        .message
        .contains("{x=3, b=true}: division by zero"));
}
