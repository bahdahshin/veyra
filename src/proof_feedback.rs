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
