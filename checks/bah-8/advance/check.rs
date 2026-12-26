use veyra::{Evaluator, Program, Value, Values};
fn main() {
    for n in 0..=256 {
        let src = format!("fn f(x:u8)->u8{{x{}}}", "+251u8".repeat(n));
        let p = Program::load(&src).unwrap();
        let mut ev = Evaluator::new(&p.defs);
        let cost = 2 * n as u64 + 1;
        let body = &p.defs[0].body;
        for x in [0, 1, 127, 254, 255] {
            let env = Values::from([("x".into(), Value::Scalar(x))]);
            ev.steps = 0;
            ev.limit = cost;
            let Value::Scalar(y) = ev.eval(body, &env, 0).unwrap() else {
                panic!()
            };
            assert_eq!(y, (x + 251 * n as u64) % 256);
            assert_eq!(ev.steps, cost);
            if n == 256 {
                for b in 0..cost {
                    ev.limit = b;
                    ev.steps = 0;
                    let e = ev.eval(body, &env, 0).unwrap_err();
                    assert!(e.message.contains("budget exhausted"));
                    assert_eq!(ev.steps, b + 1);
                }
            }
        }
    }
}
