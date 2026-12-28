use std::{env, fs, process::ExitCode};

fn main() -> ExitCode {
    let source = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    if let Ok(defs) = veyra::parse(&source) {
        for d in defs {
            let tok = &d.body.token;
            println!("{}:{}..{}", tok.line, tok.column, tok.column + tok.text.len());
        }
        return ExitCode::SUCCESS;
    }
    let mut starts = vec![(0, 0)];
    let mut offset = 0;
    for (line, text) in source.split_inclusive('\n').enumerate() {
        let mut words = text.split_whitespace();
        if offset != 0 && matches!(words.next(), Some("fn" | "proof"))
            && words.next().is_some_and(|name| !name.starts_with('(')) {
            starts.push((offset, line));
        }
        offset += text.len();
    }
    starts.push((source.len(), 0));
    for pair in starts.windows(2) {
        let (begin, line) = pair[0];
        if let Err(e) = veyra::parse(&source[begin..pair[1].0]) {
            println!("{}:{}", line + e.token.line, e.token.column);
        }
    }
    ExitCode::FAILURE
}
