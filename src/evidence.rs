//! Source-bound finite proofs. Only the producer uses the reference evaluator.
use std::io::{Read, Write};
use veyra::{Definition, Evaluator, Program, Type, Value, Values, MAX_CASES, VERSION};

mod kernel;

fn header(source: &str) -> String {
    format!("Veyra {VERSION} finite-v1 {}\n", source.len())
}

fn radix(ty: &Type) -> Result<u64, String> {
    match ty {
        Type::Bool => Ok(2),
        Type::U8 => Ok(256),
        _ => Err("unsupported proof domain".into()),
    }
}

pub(super) fn domain_size(d: &Definition) -> Result<u64, String> {
    let mut count = 1;
    for (_, ty) in &d.params {
        count *= radix(ty)?;
        if count > MAX_CASES {
            return Err("proof domain too large".into());
        }
    }
    Ok(count)
}

// Unrank the product, last binder fastest. Callers supply rank < domain_size(d).
pub(super) fn assignment(d: &Definition, mut rank: u64, env: &mut Values) -> Result<(), String> {
    for (name, ty) in d.params.iter().rev() {
        let base = radix(ty)?;
        env.insert(name.clone(), Value::Scalar(rank % base));
        rank /= base;
    }
    Ok(())
}

// No certificate field controls the domain or the number of proof declarations.
fn cases(
    defs: &[Definition],
    mut visit: impl FnMut(&Definition, &Values) -> Result<(), String>,
) -> Result<u64, String> {
    let mut total = 0;
    for d in defs.iter().filter(|d| d.proof) {
        let count = domain_size(d)?;
        let mut env = Values::new();
        for rank in 0..count {
            assignment(d, rank, &mut env)?;
            visit(d, &env).map_err(|e| format!("proof '{}' case {rank}: {e}", d.name))?;
        }
        total += count;
    }
    if total == 0 {
        return Err("no proof declarations to certify".into());
    }
    Ok(total)
}

pub fn certify(source: &str, program: &Program, mut out: impl Write) -> Result<(), String> {
    let mut ev = Evaluator::new(&program.defs);
    out.write_all(header(source).as_bytes())
        .and_then(|_| out.write_all(source.as_bytes()))
        .map_err(|e| e.to_string())?;
    cases(&program.defs, |d, env| {
        ev.steps = 0;
        match ev.eval(&d.body, env, 0).map_err(|e| e.to_string())? {
            Value::Scalar(1) => out
                .write_all(&ev.steps.to_le_bytes())
                .map_err(|e| e.to_string()),
            _ => Err("expected true".into()),
        }
    })?;
    out.flush().map_err(|e| e.to_string())
}

pub fn replay(
    source_path: &std::path::Path,
    source: &str,
    mut input: impl Read,
) -> Result<u64, String> {
    // Bound every read by the expected source and typechecked declarations.
    let mut prefix = vec![0; header(source).len() + source.len()];
    input.read_exact(&mut prefix).map_err(|e| e.to_string())?;
    if prefix.strip_prefix(header(source).as_bytes()) != Some(source.as_bytes()) {
        return Err("certificate version or source mismatch".into());
    }
    let mut defs = veyra::parse(source).map_err(|e| super::diagnostic(source_path, source, e))?;
    veyra::typecheck(&mut defs).map_err(|e| super::diagnostic(source_path, source, e))?;
    let total = cases(&defs, |d, env| {
        let mut bytes = [0; 8];
        input
            .read_exact(&mut bytes)
            .map_err(|_| "missing case evidence")?;
        kernel::check(&defs, &d.body, env, u64::from_le_bytes(bytes))
    })?;
    if input.read(&mut [0]).map_err(|e| e.to_string())? != 0 {
        return Err("trailing certificate data".into());
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn replay(source: &str, bytes: &[u8]) -> Result<u64, String> {
        super::replay(std::path::Path::new("fixture.vy"), source, bytes)
    }

    // Construct evidence without the producer, including for untrue sources.
    fn packet(source: &str, steps: &[u64]) -> Vec<u8> {
        let mut bytes =
            format!("Veyra {VERSION} finite-v1 {}\n{source}", source.len()).into_bytes();
        bytes.extend(steps.iter().flat_map(|s| s.to_le_bytes()));
        bytes
    }

    #[test]
    fn canonical_case_order_and_full_consumption() {
        let source = "proof a(){true} proof b(x:bool, y:bool){x || !y || y}";
        // false/false and false/true visit different branches.
        let expected = packet(source, &[1, 5, 6, 3, 3]);
        let mut bytes = vec![];
        certify(source, &Program::load(source).unwrap(), &mut bytes).unwrap();
        assert_eq!(bytes, expected);
        assert_eq!(replay(source, &bytes[..]).unwrap(), 5);
        for len in 0..bytes.len() {
            assert!(replay(source, &bytes[..len]).is_err());
        }
        for i in 0..bytes.len() {
            bytes[i] ^= 1;
            assert!(replay(source, &bytes[..]).is_err());
            bytes[i] ^= 1;
        }
        bytes.push(0);
        assert!(replay(source, &bytes[..]).is_err());
    }

    #[test]
    fn forged_cases_cannot_prove_false_or_trapping_claims() {
        for (source, steps, reason) in [
            ("proof p(){false}", 1, "did not return true"),
            ("proof p(){1/0==0}", 5, "division by zero"),
            ("proof p(){get([0u8],1)==0u8}", 6, "index out of bounds"),
            ("proof p(){true}", 0, "invalid case budget"),
            ("proof p(){true}", 1_000_001, "invalid case budget"),
            ("proof p(){true}", 2, "unused case steps"),
            ("proof p(){!false}", 1, "evaluation limit"),
        ] {
            let err = replay(source, &packet(source, &[steps])[..]).unwrap_err();
            assert!(err.contains(reason), "{err}");
        }
        for source in [
            "fn f()->bool{true}",
            "proof p(x:u32){true}",
            "proof p(){1}",
            "proof p(){true} proof q(){p()}",
            "proof p(){print(\"bad\")}",
        ] {
            assert!(replay(source, &packet(source, &[1])[..]).is_err());
        }
    }

    #[test]
    fn complete_domain_includes_last_counterexample() {
        let source = "proof p(x:u8,y:u8){x!=255u8 || y!=255u8}";
        let mut steps = vec![4; 65536];
        steps[65280..].fill(7);
        let err = replay(source, &packet(source, &steps)[..]).unwrap_err();
        assert!(
            err.contains("case 65535: proposition did not return true"),
            "{err}"
        );
    }

    #[test]
    fn reference_and_replay_agree_on_pure_computations() {
        for source in [
            include_str!("../examples/buffer.vy"),
            include_str!("../examples/arithmetic.vy"),
            "fn inc(x:u8)->u8{x+1u8} fn apply(f:fn(u8)->u8,x:u8)->u8{f(x)}
             proof p(x:u8){apply(inc,x)-1u8==x && (x==0u8 || x/x==1u8)}
             proof q(){4294967295*2+2==0 && 7%4==3 && !(false && 1/0==0)}",
        ] {
            let mut bytes = vec![];
            certify(source, &Program::load(source).unwrap(), &mut bytes).unwrap();
            replay(source, &bytes[..]).unwrap();
        }
    }
}
