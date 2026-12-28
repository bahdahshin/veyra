use std::{fs, path::PathBuf};
use veyra::{
    backend::{emit, Mode},
    ParsedUnit, Program,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let source = fs::read_to_string(dir.join("source"))?;
    let unit = ParsedUnit::new(&source)?;
    fs::write(dir.join("O1"), format!("{:?}", unit.definitions()))?;
    let typed = unit.annotate()?;
    let snapshot = format!("{:?}", typed.definitions());
    fs::write(dir.join("O2"), &snapshot)?;
    let p = typed.verify()?;
    assert_eq!(snapshot, format!("{:?}", p.defs));
    fs::write(dir.join("O3"), p.reference_output()?)?;
    let code = emit(&p, Mode::Hosted)?;
    assert_eq!(code, emit(&Program::load(&source)?, Mode::Hosted)?);
    for (stage, marker) in [
        ("O5", "pub extern"),
        ("O6", "let v"),
        ("O7", "get_unchecked"),
        ("O8", "vy_fn_"),
    ] {
        let view = code
            .lines()
            .filter(|line| line.contains(marker))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(dir.join(stage), view)?;
    }
    fs::write(dir.join("O9"), code)?;
    Ok(())
}
