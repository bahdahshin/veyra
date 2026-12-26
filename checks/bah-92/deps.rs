use std::collections::{BTreeMap, BTreeSet};
use veyra::{Expr, Kind};
fn dependencies(root: &Expr, known: &BTreeMap<String, BTreeSet<String>>) -> BTreeSet<String> {
    let mut stack = vec![root];
    let mut used = BTreeSet::new();
    while let Some(e) = stack.pop() {
        match &e.kind {
            Kind::Name(n) => {
                if let Some(deps) = known.get(n) {
                    used.insert(n.clone());
                    used.extend(deps.iter().cloned());
                }
            }
            Kind::Buffer(items) => stack.extend(items),
            Kind::Let(_, x, y) | Kind::Binary(_, x, y) => stack.extend([x.as_ref(), y.as_ref()]),
            Kind::If(x, y, z) => stack.extend([x.as_ref(), y.as_ref(), z.as_ref()]),
            Kind::Not(x) => stack.push(x),
            Kind::Call(f, args) => {
                stack.push(f);
                stack.extend(args)
            }
            Kind::Literal(..) | Kind::Print(_) => {}
        }
    }
    used
}
fn report(s: &str) -> veyra::Result<String> {
    let mut defs = veyra::parse(s)?;
    veyra::typecheck(&mut defs)?;
    let mut env = BTreeMap::new();
    let mut out="dependencies only, no proof verdict\ntrusted: frontend, finite enumeration, evaluator, Rust toolchain and platform\nuser axioms: none\ninvalidation: entire source\n".to_owned();
    for d in defs {
        let used = dependencies(&d.body, &env);
        if d.proof {
            out += &format!(
                "{}: [{}]\n",
                d.name,
                used.into_iter().collect::<Vec<_>>().join(", ")
            );
        } else {
            env.insert(d.name.clone(), used);
        }
    }
    Ok(out)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("expected source path")?;
    let source = std::fs::read_to_string(path)?;
    print!("{}", report(&source)?);
    Ok(())
}
#[test]
fn closure_and_order() {
    let s = "fn id(later:u8)->u8{later} fn use_id(x:u8)->u8{id(x)} fn later()->u8{0u8}
 fn apply(f:fn(u8)->u8,x:u8)->u8{f(x)}
 proof p(x:u8){true || apply(use_id,x)==x} proof q(){false}";
    assert!(report(s)
        .unwrap()
        .ends_with("p: [apply, id, use_id]\nq: []\n"));
    assert!(report("proof bad(){unbound()}").is_err());
}
