// Attached to a temporary copy of lib.rs for private-field mutation controls.
fn derive(e: &mut Expr, g: &Types, depth: usize) -> Option<Type> {
    use Type::*;
    if depth > 768 {
        return None;
    }
    let child = |x: &mut Expr| derive(x, g, depth + 1);
    let t = match &mut e.0.kind {
        Kind::Literal(n, t) => {
            let max = match t {
                Bool => 1,
                U8 => 255,
                U32 => u32::MAX as u64,
                _ => return None,
            };
            (*n <= max).then_some(t.clone())?
        }
        Kind::Name(n) => g.get(n)?.clone(),
        Kind::Print(_) => return None,
        Kind::Not(x) => (child(x)? == Bool).then_some(Bool)?,
        Kind::Buffer(xs) => {
            if !(1..=256).contains(&xs.len()) {
                return None;
            }
            for x in xs.iter_mut() {
                (child(x)? == U8).then_some(())?;
            }
            Buffer(xs.len())
        }
        Kind::Let(n, value, body) => {
            let mut env = g.clone();
            if env.insert(n.clone(), child(value)?).is_some() {
                return None;
            }
            derive(body, &env, depth + 1)?
        }
        Kind::If(cond, y, n) => {
            let a = child(y)?;
            (child(cond)? == Bool && a == child(n)?).then_some(a)?
        }
        Kind::Binary(op, l, r) => {
            let a = child(l)?;
            if child(r)? != a {
                return None;
            }
            match (op.as_str(), a) {
                ("&&" | "||", Bool)
                | ("==" | "!=", U8 | U32 | Bool)
                | ("<" | "<=" | ">" | ">=", U8 | U32) => Bool,
                ("+" | "-" | "*" | "/" | "%", num @ (U8 | U32)) => num,
                _ => return None,
            }
        }
        Kind::Call(f, args) if matches!(&f.kind,Kind::Name(s) if s=="get") => {
            let [a, i] = args.as_mut_slice() else {
                return None;
            };
            (matches!(child(a)?, Buffer(_)) && child(i)? == U32 && f.ty.is_none()).then_some(U8)?
        }
        Kind::Call(f, args) => {
            let Fn(types, result) = child(f)? else {
                return None;
            };
            if types.len() != args.len() {
                return None;
            }
            for (x, t) in args.iter_mut().zip(types) {
                (child(x)? == t).then_some(())?;
            }
            *result
        }
    };
    if e.ty.as_ref() != Some(&t) {
        return None;
    }
    e.0.ty = None;
    Some(t)
}
fn valid(source: &str, mut defs: Vec<Definition>) -> Option<()> {
    let mut globals = Types::new();
    let mut names = BTreeSet::new();
    for d in &mut defs {
        let d = &mut d.0;
        if !names.insert(d.name.clone()) {
            return None;
        }
        let mut env = globals.clone();
        let mut width = 0;
        for (n, t) in &d.params {
            if env.insert(n.clone(), t.clone()).is_some() {
                return None;
            }
            if d.proof {
                width += match t {
                    Type::Bool => 1,
                    Type::U8 => 8,
                    _ => return None,
                };
                if width > 16 {
                    return None;
                }
            }
        }
        if d.result == Type::Unit {
            if d.name != "main"
                || !d.params.is_empty()
                || d.proof
                || !matches!(d.body.kind, Kind::Print(_))
                || d.body.0.ty.take() != Some(Type::Unit)
            {
                return None;
            }
            continue;
        }
        if derive(&mut d.body, &env, 0)? != d.result {
            return None;
        }
        if d.proof {
            (d.result == Type::Bool).then_some(())?;
        } else {
            globals.insert(
                d.name.clone(),
                Type::Fn(
                    d.params.iter().map(|p| p.1.clone()).collect(),
                    Box::new(d.result.clone()),
                ),
            );
        }
    }
    (format!("{defs:?}") == format!("{:?}", parse(source).ok()?)).then_some(())
}
fn main() {
    for file in std::env::args().skip(1) {
        let source = std::fs::read_to_string(file).unwrap();
        valid(&source, Program::load(&source).unwrap().defs.clone()).unwrap()
    }
    let s = "fn a()->u32{1} fn b()->u32{a()}";
    let defs = Program::load(s).unwrap().defs.clone();
    for m in 0..3 {
        let mut v = defs.clone();
        match m {
            0 => v[0].0.body.0.token.column += 1,
            1 => v.swap(0, 1),
            _ => v[0].0.body.0.ty = Some(Type::U8),
        }
        assert!(valid(s, v).is_none());
    }
    for s in [
        "fn f(x:u32)->u32{let x=3;x}",
        "fn f()->u32{if true{1}else{missing}}",
        "fn f()->u32{if true{1}else{false}}",
    ] {
        assert!(typecheck(&mut parse(s).unwrap()).is_err());
    }
}
