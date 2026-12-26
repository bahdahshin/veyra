use veyra::{parse, Kind};
fn main() {
    for n in 0..=257 {
        for add in [false, true] {
            let prefix = "fn f()->u32{";
            let src = format!(
                "{prefix}g{}{}{}",
                "()".repeat(n),
                if add { "+1" } else { "" },
                "}"
            );
            let result = parse(&src);
            if n + usize::from(add) > 256 {
                let e = result.unwrap_err();
                assert_eq!(e.token.column, prefix.len() + 2 + 2 * 256);
                assert_eq!(e.token.text, if n > 256 { "(" } else { "+" });
                assert!(e.message.contains("chain exceeds 256"));
                continue;
            }
            let defs = result.unwrap();
            let mut expr = &defs[0].body;
            if add {
                let Kind::Binary(op, x, y) = &expr.kind else {
                    panic!()
                };
                assert_eq!(op, "+");
                assert!(matches!(y.kind, Kind::Literal(1, _)));
                expr = x;
            }
            for _ in 0..n {
                let Kind::Call(f, args) = &expr.kind else {
                    panic!()
                };
                assert!(args.is_empty());
                assert_eq!(expr.token.column, prefix.len() + 1);
                expr = f;
            }
            assert!(matches!(&expr.kind,Kind::Name(s) if s=="g"));
        }
    }
}
