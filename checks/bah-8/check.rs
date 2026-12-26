use veyra::{Evaluator, Program, Value, Values};

#[test]
fn higher_order_costs_and_results() {
    let template = "
      fn inc(a:u8)->u8{a+1u8}
      fn complement(a:u8)->u8{255u8-a}
      fn result(flag:bool,x:u8)->u8{
        let f=if flag {inc} else {complement};
        let buf=[x,f(x)];
        if x==0u8 {get(buf,1)} else {get(buf,0)/x}
      }";
    for mutated in [false, true] {
        let source = if mutated {
            template.replace("x==0u8", "x!=0u8")
        } else {
            template.to_owned()
        };
        let p = Program::load(&source).unwrap();
        let mut evaluator = Evaluator::new(&p.defs);
        let body = &p.defs[2].body;
        for flag in [false, true] {
            for x in 0..=255u8 {
                let env = Values::from([
                    ("x".to_owned(), Value::Scalar(x.into())),
                    ("flag".to_owned(), Value::Scalar(flag.into())),
                ]);
                let take_callback = (x == 0) ^ mutated;
                // Bindings cost 1+3+1+8; selected arm costs 3 or 5.
                let cost = 13 + 1 + 3 + if take_callback { 3 } else { 5 };
                for budget in 0..=cost {
                    evaluator.steps = 0;
                    evaluator.limit = budget;
                    let outcome = evaluator.eval(body, &env, 0);
                    assert_eq!(evaluator.steps, cost.min(budget + 1));
                    if budget < cost {
                        assert!(outcome.unwrap_err().message.contains("budget exhausted"));
                    } else if !take_callback && x == 0 {
                        let error = outcome.unwrap_err();
                        assert_eq!(error.token.text, "/");
                        assert_eq!(error.message, "division by zero");
                    } else {
                        let expected = if !take_callback {
                            1
                        } else if flag {
                            x.wrapping_add(1)
                        } else {
                            !x
                        };
                        let Value::Scalar(result) = outcome.unwrap() else {
                            panic!("expected byte")
                        };
                        assert_eq!(result, u64::from(expected));
                    }
                }
            }
        }
    }
}
