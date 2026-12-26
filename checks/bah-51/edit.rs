use std::fs;
fn format_file(src: &str) -> Result<String, String> {
    veyra::parse(src).map_err(|e| e.to_string())?;
    let mut out = String::new();
    let mut depth = 0usize;
    for line in src.lines() {
        let line = line.trim_matches(|c: char| c.is_ascii_whitespace());
        if !line.is_empty() {
            let indent = depth.saturating_sub(usize::from(line.starts_with('}')));
            out.push_str(&"    ".repeat(indent));
            out.push_str(line);
        }
        out.push('\n');
        let mut chars = line.chars().peekable();
        let mut quoted = false;
        while let Some(c) = chars.next() {
            match c {
                '\\' if quoted => {
                    chars.next();
                }
                '"' => quoted = !quoted,
                '/' if !quoted && chars.peek() == Some(&'/') => break,
                '{' if !quoted => depth += 1,
                '}' if !quoted => depth = depth.checked_sub(1).ok_or("unbalanced")?,
                _ => {}
            }
        }
    }
    veyra::parse(&out).map_err(|e| e.to_string())?;
    Ok(out)
}
fn tags(file: &str, s: &str) -> Result<String, String> {
    if file.chars().any(char::is_control) {
        return Err("unsupported path".into());
    }
    let mut defs = veyra::parse(s).map_err(|e| e.to_string())?;
    veyra::typecheck(&mut defs).map_err(|e| e.to_string())?;
    let mut lines = vec![];
    for d in defs {
        let args = d
            .params
            .iter()
            .map(|(n, t)| format!("{n}: {t}"))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!(
            "{}\t{}\t{};\"\t{}\tsignature:({args}) -> {}\n",
            d.name,
            file,
            d.token.line,
            if d.proof { "p" } else { "f" },
            d.result
        ));
    }
    lines.sort();
    Ok(lines.concat())
}
fn main() -> Result<(), String> {
    let a = std::env::args().collect::<Vec<_>>();
    if a.len() != 3 {
        return Err("edit format|tags FILE".into());
    }
    let s = fs::read_to_string(&a[2]).map_err(|e| e.to_string())?;
    let out = match a[1].as_str() {
        "format" => format_file(&s)?,
        "tags" => tags(&a[2], &s)?,
        _ => return Err("expected format or tags".into()),
    };
    print!("{out}");
    Ok(())
}
