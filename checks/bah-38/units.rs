use std::{
    collections::BTreeSet,
    fs,
    io::{self, Write},
    path::PathBuf,
};
use veyra::{parse, Program};
fn combine(paths: &[PathBuf]) -> Result<String, String> {
    if paths.is_empty() {
        return Err("usage: units FILE...".into());
    }
    let mut seen = BTreeSet::new();
    let mut source = String::new();
    let mut locations = Vec::new();
    let mut first = 1;
    for path in paths {
        let file = fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if !seen.insert(file.clone()) {
            return Err(format!("duplicate unit {}", path.display()));
        }
        let text = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", path.display()))?;
        parse(&text).map_err(|e| format!("{}:{e}", path.display()))?;
        locations.push((first, path));
        first += text.as_bytes().iter().filter(|&&c| c == b'\n').count() + 1;
        source.push_str(&text);
        source.push('\n');
    }
    Program::load(&source).map_err(|e| {
        let (start, path) = locations
            .iter()
            .rev()
            .find(|(start, _)| *start <= e.token.line)
            .unwrap();
        format!(
            "{}:{}:{}: {}\n{}",
            path.display(),
            e.token.line - start + 1,
            e.token.column,
            e.message,
            e.help
        )
    })?;
    Ok(source)
}
fn main() -> Result<(), String> {
    let paths = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let source = combine(&paths)?;
    io::stdout()
        .write_all(source.as_bytes())
        .map_err(|e| e.to_string())
}
