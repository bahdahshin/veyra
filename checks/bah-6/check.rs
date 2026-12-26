use veyra::{parse, Expr, Kind};

// Independent grammar oracle: split at the last loose operator in a strip.
// The parser instead consumes tokens left to right with a rising minimum.
const TIERS: &[&[&str]] = &[
    &["||"],
    &["&&"],
    &["==", "!="],
    &["<", ">", "<=", ">="],
    &["+", "-"],
    &["*", "/", "%"],
];

fn compare(e: &Expr, ops: &[(&str, usize)], first: usize) {
    if ops.is_empty() {
        let Kind::Name(name) = &e.kind else {
            panic!("expected variable")
        };
        assert_eq!(name, &format!("x{first}"));
        return;
    }
    let split = TIERS
        .iter()
        .find_map(|tier| ops.iter().rposition(|(name, _)| tier.contains(name)))
        .unwrap();
    let Kind::Binary(name, l, r) = &e.kind else {
        panic!("expected binary expression")
    };
    let (op, col) = ops[split];
    assert_eq!(name, op);
    assert_eq!((e.token.line, e.token.column), (2, col));
    assert_eq!(e.token.text, op);
    compare(l, &ops[..split], first);
    compare(r, &ops[split + 1..], first + split + 1);
}

#[test]
fn all_operator_triples() {
    let ops = TIERS
        .iter()
        .flat_map(|tier| tier.iter().copied())
        .collect::<Vec<_>>();
    let mut checked = 0;
    for &a in &ops {
        for &b in &ops {
            for &c in &ops {
                let mut body = "x0".to_owned();
                let mut tokens = vec![];
                for (i, op) in [a, b, c].into_iter().enumerate() {
                    tokens.push((op, body.len() + 1));
                    body.push_str(&format!("{op}x{}", i + 1));
                }
                let source = format!("fn f()->bool{{ // λ🙂\r\n{body}}}");
                let defs = parse(&source).unwrap_or_else(|e| panic!("{source}: {e}"));
                compare(&defs[0].body, &tokens, 0);
                // Remove the final operand. Even a short-circuited arm must parse.
                let bad = source.replace("x3}", "}");
                let error = parse(&bad).unwrap_err();
                assert_eq!(error.token.text, "}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 2197);
}
