use veyra::{
    parse, typecheck, verify, Definition, Evaluator, Type, Value, Values, MAX_CASES, MAX_STEPS,
};
fn ranks(defs: &[Definition], fuel: u64) -> Result<Vec<String>, String> {
    let mut reports = vec![];
    let mut ev = Evaluator::new(defs);
    ev.limit = fuel;
    for d in defs.iter().filter(|d| d.proof) {
        let width = |t: &Type| match t {
            Type::Bool => 1,
            Type::U8 => 8,
            _ => unreachable!(),
        };
        let bits = d.params.iter().map(|(_, t)| width(t)).sum::<usize>();
        let count = 1u64.checked_shl(bits as u32).unwrap();
        assert!(count <= MAX_CASES);
        // A prefix p owns the contiguous rank interval [p * 2^k,(p+1) * 2^k)
        // for k remaining bits. Successive child digits partition this interval
        // without overlap and in ascending order. At k=0 its sole rank is p.
        for rank in 0..count {
            let mut shift = bits;
            let mut env = Values::new();
            let mut label = vec![];
            for (name, t) in &d.params {
                shift -= width(t);
                let v = (rank >> shift) & ((1 << width(t)) - 1);
                assert!(env.insert(name.clone(), Value::Scalar(v)).is_none());
                let text = if *t == Type::Bool {
                    (v == 1).to_string()
                } else {
                    v.to_string()
                };
                label.push(format!("{name}={text}"));
            }
            assert_eq!(shift, 0);
            ev.steps = 0;
            let assignment = label.join(", ");
            match ev.eval(&d.body, &mut env, 0) {
                Ok(Value::Scalar(1)) => (),
                Ok(Value::Scalar(0)) => {
                    return Err(format!(
                        "proof '{}' false; counterexample {{{assignment}}}",
                        d.name
                    ))
                }
                Ok(_) => panic!("invalid boolean"),
                Err(e) => {
                    return Err(format!(
                        "proof '{}' failed at {{{assignment}}}: {}",
                        d.name, e.message
                    ))
                }
            }
        }
        reports.push(format!(
            "verified {}: exhaustive finite proof, {count} cases; no user axioms",
            d.name
        ));
    }
    Ok(reports)
}
fn check(src: &str) {
    let mut defs = parse(src).unwrap();
    typecheck(&mut defs).unwrap();
    for fuel in [0, 1, 4, 8, MAX_STEPS] {
        let actual = verify(&defs, fuel).map_err(|e| e.message);
        assert_eq!(ranks(&defs, fuel), actual);
    }
}
fn main() {
    for file in std::env::args().skip(1) {
        check(&std::fs::read_to_string(file).unwrap())
    }
    for n in 0..=16 {
        let params = (0..n)
            .map(|i| format!("p{i}:bool"))
            .collect::<Vec<_>>()
            .join(",");
        check(&format!("proof all({params}){{true}}"));
    }
    for idx in [0, 1, 2] {
        check(&format!("fn a(x:u8)->u8{{x+1u8}} fn use_it(f:fn(u8)->u8,x:u8)->u8{{f(x)}} proof before(){{true}} proof law(flag:bool,x:u8,y:bool){{let b=[x,use_it(a,x)]; !flag || y || get(b,{idx})==x}} proof last(){{false}}"))
    }
}
