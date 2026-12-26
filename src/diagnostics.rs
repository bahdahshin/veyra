//! veyra-diagnostics-v1. The ordinary human diagnostic remains unchanged.
use std::fmt::Write;
use std::path::Path;
use veyra::{
    backend::{self, Mode},
    Definition, Diagnostic, Program, Token,
};

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x00'..='\x1f' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn secondary(defs: &[Definition], e: &Diagnostic) -> Option<(&'static str, Token)> {
    if e.message.starts_with("duplicate definition ") {
        let d = defs.iter().find(|d| d.name == e.token.text)?;
        return Some(("first declaration", d.token.clone()));
    }
    if let Some(rest) = e.message.strip_prefix("proof '") {
        let name = rest.split_once('\'')?.0;
        let d = defs.iter().find(|d| d.proof && d.name == name)?;
        if (d.token.line, d.token.column) != (e.token.line, e.token.column) {
            return Some(("proof declaration", d.token.clone()));
        }
    }
    if e.message.starts_with("unknown name ") {
        let d = defs.iter().find(|d| d.name == e.token.text)?;
        return Some(("declaration unavailable here", d.token.clone()));
    }
    None
}

enum Phase {
    Syntax,
    Type,
    Proof,
    Backend,
}

// The public library diagnostic has no phase. Identify the failing pass
// independently from the optional refinements for known diagnostic prose.
fn classify(phase: Phase, msg: &str) -> (&'static str, &'static str) {
    if [
        "source nesting limit exceeded",
        "body exceeds 256 let bindings",
        "expression chain exceeds 256 operations",
        "typechecking depth limit exceeded",
        "proof exceeds 65536 cases",
    ]
    .iter()
    .any(|prefix| msg.starts_with(prefix))
        || msg.ends_with("evaluation budget exhausted; no verification result")
        || msg.ends_with("evaluation nesting limit exceeded; no verification result")
    {
        return ("resource", "VY4001");
    }
    match phase {
        Phase::Syntax => ("syntax", "VY1001"),
        Phase::Type if msg.starts_with("duplicate definition ") => ("type", "VY2002"),
        Phase::Type if msg.starts_with("unknown name ") => ("type", "VY2003"),
        Phase::Type => ("type", "VY2001"),
        Phase::Proof if msg.contains(" false; counterexample ") => ("proof", "VY3002"),
        Phase::Proof => ("proof", "VY3001"),
        Phase::Backend => ("backend", "VY5001"),
    }
}

fn render(phase: Phase, e: &Diagnostic, defs: &[Definition]) -> String {
    let (kind, code) = classify(phase, &e.message);
    let related = secondary(defs, e)
        .map(|(label, t)| {
            format!(
                r#"{{"message":{},"line":{},"column":{}}}"#,
                quote(label),
                t.line,
                t.column
            )
        })
        .unwrap_or_default();
    format!(
        r#"{{"code":"{code}","category":"{kind}","line":{},"column":{},"message":{},"help":{},"related":[{related}]}}"#,
        e.token.line,
        e.token.column,
        quote(&e.message),
        quote(&e.help)
    )
}

fn inspect(source: &str, mode: Option<Mode>) -> Result<(), String> {
    // Diagnose the first failing phase only on error. Success always
    // requires normal exhaustive verification of the exact input.
    let program = Program::load(source).map_err(|e| match veyra::parse(source) {
        Err(_) => render(Phase::Syntax, &e, &[]),
        Ok(mut defs) => {
            let phase = if veyra::typecheck(&mut defs).is_err() {
                Phase::Type
            } else {
                Phase::Proof
            };
            render(phase, &e, &defs)
        }
    })?;
    if let Some(mode) = mode {
        backend::emit(&program, mode).map_err(|e| render(Phase::Backend, &e, &program.defs))?;
    }
    Ok(())
}

pub(super) fn check(path: &Path, source: &str, mode: Option<Mode>) -> u8 {
    let (code, error) = match inspect(source, mode) {
        Ok(()) => (0, String::new()),
        Err(e) => (1, e),
    };
    println!(
        r#"{{"format":"veyra-diagnostics-v1","file":{},"diagnostics":[{error}]}}"#,
        quote(&path.to_string_lossy())
    );
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_ids_and_related_sites() {
        for (src, mode, id, related) in [
            ("fn", None, "VY1001", ""),
            ("fn f()->u32{true}", None, "VY2001", ""),
            (
                "fn f()->u32{0}\nfn f()->u32{1}",
                None,
                "VY2002",
                r#""first declaration","line":1,"column":4"#,
            ),
            (
                "fn f()->u32{g()}\nfn g()->u32{1}",
                None,
                "VY2003",
                r#""declaration unavailable here","line":2"#,
            ),
            (
                "fn f()->u32{1/0}\nproof p(){f()==0}",
                None,
                "VY3001",
                r#""proof declaration","line":2"#,
            ),
            ("proof p(){false}", None, "VY3002", ""),
            ("proof p(a:u8,b:u8,c:bool){true}", None, "VY4001", ""),
            ("fn f()->u32{0}", Some(Mode::Hosted), "VY5001", ""),
            (
                "fn main()->unit{print(\"test\")}",
                Some(Mode::Freestanding),
                "VY5001",
                "",
            ),
        ] {
            let diagnostic = inspect(src, mode).unwrap_err();
            assert!(
                diagnostic.contains(id) && diagnostic.contains(related),
                "{diagnostic}"
            );
        }
        assert_eq!(quote("a\"\\\n\t\0λ"), r#""a\"\\\u000a\u0009\u0000λ""#);
        assert!(inspect("proof p(){true}", None).is_ok());
    }
}
