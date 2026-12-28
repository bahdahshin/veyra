//! Structured feedback on source obligations, never an emission authorization.
use super::{diagnostic, evidence};
use std::path::Path;
use veyra::{Definition, Diagnostic, Evaluator, Type, Value, Values, VERSION};

// The only source strings in JSON are lexer-checked ASCII identifiers.
// Arbitrary diagnostic text and paths stay on stderr.
fn bindings(d: &Definition, env: &Values) -> String {
    d.params
        .iter()
        .map(|(name, ty)| {
            let Value::Scalar(n) = env[name] else {
                unreachable!("typed proof binder")
            };
            match ty {
                Type::Bool => format!(r#""{name}":{}"#, n != 0),
                Type::U8 => format!(r#""{name}":{n}"#),
                _ => unreachable!("checked proof binder"),
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn classify(e: &Diagnostic) -> (&'static str, &'static str) {
    // Evaluator errors are textual. Recognize known traps conservatively.
    // New errors must never become counterexamples by default.
    match e.message.as_str() {
        "division by zero" => ("trap", "zero_divisor"),
        msg if msg.starts_with("buffer index ") => ("trap", "index_out_of_bounds"),
        msg if msg.starts_with("evaluation budget exhausted") => ("unresolved", "step_limit"),
        msg if msg.starts_with("evaluation nesting limit") => ("unresolved", "depth_limit"),
        _ => ("unresolved", "evaluation_error"),
    }
}

pub(super) fn check(path: &Path, source: &str) -> Result<u8, String> {
    let mut defs = veyra::parse(source).map_err(|e| diagnostic(path, source, e))?;
    veyra::typecheck(&mut defs).map_err(|e| diagnostic(path, source, e))?;
    let mut evaluator = Evaluator::new(&defs);
    let mut obligations = Vec::new();
    let mut failure = None;
    for d in defs.iter().filter(|d| d.proof) {
        let total = evidence::domain_size(d)?;
        let mut passed = 0;
        let mut status = "skipped";
        let mut detail = String::new();
        if failure.is_none() {
            let mut env = Values::new();
            for rank in 0..total {
                evidence::assignment(d, rank, &mut env)?;
                evaluator.steps = 0;
                let (outcome, reason, mut error) = match evaluator.eval(&d.body, &env, 0) {
                    Ok(Value::Scalar(1)) => {
                        passed += 1;
                        continue;
                    }
                    Ok(Value::Scalar(0)) => (
                        "false",
                        "returned_false",
                        Diagnostic {
                            token: d.body.token.clone(),
                            message: "predicate returned false".into(),
                            help: "Check the predicate and its callees with these bindings.".into(),
                        },
                    ),
                    Ok(_) => return Err("expected a Boolean proof result".into()),
                    Err(e) => {
                        let (status, reason) = classify(&e);
                        (status, reason, e)
                    }
                };
                status = outcome;
                let inputs = bindings(d, &env);
                detail = format!(
                    r#","case":{{"rank":{rank},"bindings":{{{inputs}}},"reason":"{reason}","line":{},"column":{},"steps":{}}}"#,
                    error.token.line, error.token.column, evaluator.steps
                );
                error.message = format!(
                    "proof '{}' case {} of {total} {{{inputs}}}: {}",
                    d.name,
                    rank + 1,
                    error.message
                );
                failure = Some(diagnostic(path, source, error));
                break;
            }
            if passed == total {
                status = "verified";
            }
        }
        obligations.push(format!(
            r#"{{"proof":"{}","line":{},"column":{},"status":"{status}","passed":{passed},"total":{total}{detail}}}"#,
            d.name, d.token.line, d.token.column
        ));
    }
    println!(
        r#"{{"format":"veyra-proof-v1","version":"{VERSION}","scope":"finite","user_axioms":0,"obligations":[{}]}}"#,
        obligations.join(",")
    );
    if let Some(message) = failure {
        return Err(message);
    }
    Ok(0)
}

/// A cache key can select a candidate but can never authorize a proof.
pub(super) fn cached(path: &Path, source: &str, dir: &Path) -> Result<u8, String> {
    use std::fs::{self, File, OpenOptions};
    use std::hash::{Hash, Hasher};
    use std::io::{BufReader, ErrorKind, Write};

    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut key = std::collections::hash_map::DefaultHasher::new();
    fs::read(executable).map_err(|e| e.to_string())?.hash(&mut key);
    (VERSION, veyra::MAX_CASES, veyra::MAX_STEPS, source).hash(&mut key);
    let candidate = dir.join(format!("{:016x}.vpc", key.finish()));
    let explain = |e| format!("{}: {e}", candidate.display());
    let (status, cases) = match File::open(&candidate) {
        Ok(file) => {
            let count = evidence::replay(path, source, BufReader::new(file))
                .map_err(|e| format!("{}: {e}", candidate.display()))?;
            ("hit", count)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let program = match veyra::Program::load(source) {
                Ok(p) => p,
                Err(original) => {
                    // Diagnostics alone must never turn a rejected load into success.
                    check(path, source)?;
                    return Err(diagnostic(path, source, original));
                }
            };
            let mut bytes = Vec::new();
            evidence::certify(source, &program, &mut bytes)?;
            let count = evidence::replay(path, source, &bytes[..])?;
            let mut out = OpenOptions::new().create_new(true).write(true)
                .open(&candidate).map_err(explain)?;
            if let Err(e) = out.write_all(&bytes).and_then(|_| out.sync_all()) {
                drop(out);
                let _ = fs::remove_file(&candidate);
                return Err(explain(e));
            }
            ("miss", count)
        }
        Err(e) => return Err(explain(e)),
    };
    println!(r#"{{"format":"veyra-replay-v1","cache":"{status}","cases":{cases}}}"#);
    Ok(0)
}
