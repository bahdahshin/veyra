use veyra::{
    backend::{emit, Mode},
    Program, Type,
};
fn map(src: &str, mode: Mode) -> Result<String, String> {
    let p = Program::load(src).map_err(|e| e.to_string())?;
    let code = emit(&p, mode).map_err(|e| e.to_string())?;
    let lines: Vec<_> = code.lines().collect();
    let mut spans = lines
        .iter()
        .enumerate()
        .filter(|(_, s)| s.starts_with("pub extern \"C\" fn vy_fn_"));
    let mut out = String::new();
    for d in p.defs.iter().filter(|d| !d.proof && d.result != Type::Unit) {
        let (i, first) = spans.next().ok_or("generated function missing")?;
        let symbol = format!("vy_fn_{}", d.name);
        if !first.starts_with(&format!("pub extern \"C\" fn {symbol}(")) {
            return Err("symbol mismatch".into());
        }
        // The next item starts at column one, whereas generated local bindings
        // cannot start with an item attribute or wrapper signature.
        let end = (i + 1..lines.len())
            .find(|j| lines[*j].starts_with("#[no_mangle]") || lines[*j].starts_with("fn main()"))
            .unwrap_or(lines.len());
        let start = d.token.column;
        let finish = start + d.name.len();
        let original = src
            .split('\n')
            .nth(d.token.line - 1)
            .ok_or("missing source line")?;
        if original.get(start - 1..finish - 1) != Some(d.name.as_str()) {
            return Err("source range mismatch".into());
        }
        out += &format!(
            "{symbol}\t{}\t{end}\t{}\t{start}\t{finish}\n",
            i + 1,
            d.token.line
        );
    }
    if spans.next().is_some() {
        return Err("extra generated symbol".into());
    }
    Ok(out)
}
fn main() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let (filename, mode) = match args.as_slice() {
        [s] => (s, Mode::Hosted),
        [opt, s] if opt == "--object" => (s, Mode::Freestanding),
        _ => return Err("usage: map [--object] FILE".into()),
    };
    let source = std::fs::read_to_string(filename).map_err(|e| e.to_string())?;
    print!("{}", map(&source, mode)?);
    Ok(())
}
