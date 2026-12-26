use veyra::{Definition, Type};
fn explain(d: &Definition, mut rank: u64) -> Option<String> {
    if !d.proof {
        return None;
    }
    let mut result = vec![];
    for (name, ty) in d.params.iter().rev() {
        let value = match ty {
            Type::Bool => (rank % 2 != 0).to_string(),
            Type::U8 => (rank % 256).to_string(),
            _ => return None,
        };
        rank /= if *ty == Type::Bool { 2 } else { 256 };
        result.push(format!("{name}={value}"))
    }
    if rank != 0 {
        return None;
    }
    result.reverse();
    Some(format!("{{{}}}", result.join(", ")))
}
#[test]
fn witnesses() {
    for (case, term) in [(1023, "false"), (1022, "1 / 0 == 1")] {
        let s = format!(
            "proof p(a:bool,x:u8,b:bool){{if a && x==255u8 && b=={}{{{term}}}else{{true}}}}",
            case % 2 == 1
        );
        let mut defs = veyra::parse(&s).unwrap();
        veyra::typecheck(&mut defs).unwrap();
        let witness = explain(&defs[0], case).unwrap();
        assert!(veyra::verify(&defs, veyra::MAX_STEPS)
            .unwrap_err()
            .message
            .contains(&witness));
        assert_eq!(explain(&defs[0], 1024), None);
        let all: std::collections::BTreeSet<_> =
            (0..1024).map(|r| explain(&defs[0], r).unwrap()).collect();
        assert_eq!(all.len(), 1024);
    }
}
