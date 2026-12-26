use veyra::{Kind, Program};
const NEW: &str = include_str!("explicit.txt");
fn check(src: &str) -> Result<Program, String> {
    let mut lowered = String::new();
    let mut claims = std::collections::BTreeMap::new();
    for (line, text) in src.lines().enumerate() {
        let n = line + 1;
        let text = text.trim();
        if let Some(sig) = text
            .strip_prefix("fn ")
            .or_else(|| text.strip_prefix("proof "))
        {
            let (_, tail) = sig.split_once('(').ok_or("expected parameter list")?;
            let (args, after) = tail.split_once(')').ok_or("expected )")?;
            for arg in args.split(',').filter(|s| !s.is_empty()) {
                if !arg.contains(':') {
                    return Err(format!("{n}: declare the parameter type, e.g. {arg}: u8"));
                }
            }
            if text.starts_with("fn ") && !after.trim_start().starts_with("->") {
                return Err(format!("{n}: declare the result type, e.g. -> u8"));
            }
        }
        if let Some(binding) = text.strip_prefix("let ") {
            let (left, rhs) = binding.split_once('=').ok_or("missing initializer")?;
            let (name, ty) = left.split_once(':').ok_or_else(|| {
                format!("{n}: declare the local type, e.g. let {}: u8", left.trim())
            })?;
            claims.insert(n, ty.trim());
            lowered.push_str(&format!("let {} ={}", name.trim(), rhs));
        } else {
            lowered.push_str(text);
        }
        lowered.push('\n');
    }
    let program = Program::load(&lowered).map_err(|e| e.to_string())?;
    for def in &program.defs {
        let mut body = &def.body;
        while let Kind::Let(_, init, rest) = &body.kind {
            let expected = init.ty.as_ref().unwrap().to_string();
            if claims.remove(&body.token.line) != Some(expected.as_str()) {
                return Err(format!("{}: expected {expected}", body.token.line));
            }
            body = rest;
        }
    }
    if !claims.is_empty() {
        return Err("unsupported nested binding".into());
    }
    Ok(program)
}
fn format(src: &str) -> String {
    let mut depth = 0usize;
    let mut result = String::new();
    for line in src.lines() {
        let text = line.trim();
        if text == "}" {
            depth -= 1;
        }
        if !text.is_empty() {
            result.push_str(&"    ".repeat(depth));
            result.push_str(text);
        }
        result.push('\n');
        if text.ends_with('{') {
            depth += 1;
        }
    }
    result
}
#[test]
fn migration() {
    let p = Program::load(include_str!("current.vy")).unwrap();
    let q = check(NEW).unwrap();
    assert_eq!(p.defs.len(), q.defs.len());
    for (a, b) in p.defs.iter().zip(&q.defs) {
        assert_eq!(
            (&a.name, &a.params, &a.result),
            (&b.name, &b.params, &b.result)
        );
    }
    assert_eq!(p.reports, q.reports);
    assert_eq!(p.reference_output().unwrap(), q.reference_output().unwrap());
    assert_eq!(q.reference_output().unwrap(), b"5\n");
    let once = format(&NEW.replace("    ", ""));
    assert_eq!(once, NEW);
    assert_eq!(format(&once), once);
}
#[test]
fn actionable_errors() {
    for (a, b, expected) in [
        ("x: u8", "x", "parameter type"),
        ("-> u8", "", "result type"),
        ("total: u8", "total", "local type"),
        ("total: u8", "total: u32", "expected u8"),
    ] {
        assert!(check(&NEW.replacen(a, b, 1))
            .unwrap_err()
            .contains(expected));
    }
}
