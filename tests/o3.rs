//! Arithmetic refinement at the typed evaluator boundary (BAH-8).
use veyra::{Evaluator, Program, Value, Values};

// Mathematical operations fit in i128 for both widths, including products
// and negative differences. None represents exactly the DivZero outcome.
fn reference(op: char, a: u64, b: u64, bits: u32) -> Option<u64> {
    let (a, b) = (i128::from(a), i128::from(b));
    let n = match op {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => a.checked_div(b)?,
        '%' => a - b * a.checked_div(b)?,
        _ => unreachable!(),
    };
    Some(n.rem_euclid(1i128 << bits) as u64)
}

fn compare(bits: u32, inputs: &[u64]) {
    for op in ['+', '-', '*', '/', '%'] {
        let source = format!("fn f(a: u{bits}, b: u{bits})->u{bits} {{\n  a {op} b\n}}");
        let program = Program::load(&source).unwrap();
        let mut ev = Evaluator::new(&program.defs);
        let mut env = Values::new();
        for &a in inputs {
            env.insert("a".into(), Value::Scalar(a));
            for &b in inputs {
                env.insert("b".into(), Value::Scalar(b));
                ev.steps = 0;
                let actual = ev.eval(&program.defs[0].body, &env, 0);
                assert_eq!(ev.steps, 3);
                match (reference(op, a, b, bits), actual) {
                    (Some(want), Ok(Value::Scalar(got))) => {
                        assert_eq!(got, want, "{a} {op} {b} at u{bits}");
                    }
                    (None, Err(e)) => {
                        assert_eq!(e.message, "division by zero");
                        assert_eq!((e.token.line, e.token.column), (2, 5));
                        assert_eq!(e.token.text, op.to_string());
                    }
                    mismatch => panic!("{a} {op} {b} at u{bits}: {mismatch:?}"),
                }
            }
        }
    }
}

#[test]
fn all_byte_pairs() {
    compare(8, &(0..=255).collect::<Vec<_>>());
}

#[test]
fn word_boundaries() {
    let mut values = vec![0, u64::from(u32::MAX), 0xaaaa_aaaa, 0x5555_5555];
    for shift in 0..32 {
        let power = 1u64 << shift;
        values.extend([power - 1, power, power + 1]);
    }
    values.sort_unstable();
    values.dedup();
    compare(32, &values);
}

#[test]
fn intermediate_results_are_narrowed_before_division() {
    for bits in [8, 32] {
        let max = (1u64 << bits) - 1;
        // A final mask alone would give a nonzero quotient.
        let source = format!("fn f()->u{bits} {{ ({max}u{bits} + 1u{bits}) / 2u{bits} }}");
        let program = Program::load(&source).unwrap();
        let mut ev = Evaluator::new(&program.defs);
        assert!(matches!(
            ev.eval(&program.defs[0].body, &Values::new(), 0),
            Ok(Value::Scalar(0))
        ));
        assert_eq!(ev.steps, 5);
    }
}

#[test]
fn first_arithmetic_trap_keeps_its_site() {
    // The evaluator iterates left chains and recurses on right operands.
    for (body, site, visits) in [
        ("1 / 0 + 2 % 0", ("/", 3), 4),
        ("1 / (2 % 0)", ("%", 8), 5),
        ("1 + 2 - 3 % 0", ("%", 11), 7),
    ] {
        let program = Program::load(&format!("fn f()->u32 {{\n{body}\n}}")).unwrap();
        let mut ev = Evaluator::new(&program.defs);
        let err = ev
            .eval(&program.defs[0].body, &Values::new(), 0)
            .unwrap_err();
        assert_eq!(err.message, "division by zero");
        assert_eq!(err.token.line, 2);
        assert_eq!((err.token.text.as_str(), err.token.column), site);
        assert_eq!(ev.steps, visits);
    }
}
