use std::io::{self, Write};
fn main() {
    let path = std::env::args_os().nth(2).unwrap();
    let mode = std::fs::read_to_string(path).unwrap();
    eprintln!("started {}", mode.trim());
    println!("partial result");
    io::stdout().flush().unwrap();
    match mode.trim() {
        "memory" => {
            if Vec::<u8>::new().try_reserve_exact(768 << 20).is_err() {
                std::process::exit(1);
            }
        }
        "output" => io::stdout().write_all(&vec![0; 3 << 20]).unwrap(),
        "time" => std::thread::sleep(std::time::Duration::from_secs(19)),
        _ => panic!("unexpected mode"),
    }
}
