use std::collections::BTreeMap;
use veyra::{Expr, Kind, Program};
fn inspect(e: &Expr, types: &mut BTreeMap<usize, String>) -> Result<(), String> {
    match &e.kind {
        Kind::Let(name, x, r) => {
            let n = e.token.line;
            let ty = x.ty.as_ref().unwrap().to_string();
            if types.remove(&n) != Some(ty.clone()) {
                return Err(format!("line {n} use let {name}: {ty}"));
            }
            inspect(x, types)?;
            inspect(r, types)?
        }
        Kind::If(a, b, c) => {
            inspect(a, types)?;
            inspect(b, types)?;
            inspect(c, types)?
        }
        Kind::Binary(_, a, b) => {
            inspect(a, types)?;
            inspect(b, types)?
        }
        Kind::Call(f, args) => {
            inspect(f, types)?;
            for arg in args {
                inspect(arg, types)?
            }
        }
        Kind::Buffer(xs) => {
            for x in xs {
                inspect(x, types)?
            }
        }
        Kind::Not(x) => inspect(x, types)?,
        _ => {}
    }
    Ok(())
}
fn annotated(src: &str) -> Result<Program, String> {
    let mut types = BTreeMap::new();
    let mut plain = String::new();
    for (i, line) in src.lines().enumerate() {
        if let Some((lhs, rhs)) = line
            .trim_start()
            .strip_prefix("let ")
            .and_then(|s| s.split_once('='))
        {
            if let Some((name, t)) = lhs.split_once(':') {
                types.insert(i + 1, t.trim().to_owned());
                plain.push_str(&format!("let {name}={rhs}\n"));
                continue;
            }
        }
        plain.push_str(line);
        plain.push('\n');
    }
    let p = Program::load(&plain).map_err(|e| e.to_string())?;
    for d in &p.defs {
        inspect(&d.body, &mut types)?
    }
    if !types.is_empty() {
        return Err("unmatched annotation".into());
    }
    Ok(p)
}
#[test]
fn branches() {
    let s = include_str!("branch.txt");
    let p = annotated(s).unwrap();
    assert_eq!(p.reference_output().unwrap(), b"42\n");
    let q = Program::load(&s.replace("low: u8", "low").replace("high: u8", "high")).unwrap();
    assert_eq!(p.reports, q.reports);
    for bad in ["high", "high: bool", "high: u8: u8"] {
        assert_eq!(
            annotated(&s.replace("high: u8", bad)).unwrap_err(),
            "line 6 use let high: u8"
        )
    }
}
