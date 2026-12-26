use veyra::{parse, Type, MAX_CASES};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(std::env::args_os().nth(1).ok_or("expected source")?)?;
    let mut remaining = MAX_CASES;
    for proof in parse(&input)?.iter().filter(|d| d.proof) {
        let mut cases = 1u64;
        for (_, ty) in &proof.params {
            let size = match ty {
                Type::Bool => 2,
                Type::U8 => 256,
                _ => return Err("unsupported proof parameter".into()),
            };
            cases = cases.checked_mul(size).ok_or("case product overflow")?;
        }
        remaining = remaining.checked_sub(cases).ok_or("aggregate case limit exceeded")?;
    }
    Ok(())
}
