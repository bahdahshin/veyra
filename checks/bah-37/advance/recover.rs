use std::process::ExitCode;

fn main() -> std::io::Result<ExitCode> {
    let path = std::env::args_os().nth(1).expect("expected source path");
    let source = std::fs::read_to_string(path)?;
    let original = match veyra::parse(&source) {
        Ok(_) => return Ok(ExitCode::SUCCESS),
        Err(error) => error,
    };
    let mut count = 0;
    for (index, line) in source.split('\n').enumerate() {
        if let Err(error) = veyra::parse(line) {
            eprintln!("{}:{}: {} ({})", index + 1, error.token.column, error.message, error.help);
            count += 1;
            if count == 32 {
                break;
            }
        }
    }
    if count == 0 {
        eprintln!("{original}");
    }
    Ok(ExitCode::FAILURE)
}
