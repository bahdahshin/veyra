mod stream;
use std::{env, fs::File, io};

#[no_mangle]
pub extern "C" fn veyra_trap(_: u32, _: u32) -> ! {
    std::process::exit(2)
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let input = args.next();
    if args.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: hex [FILE]",
        ));
    }
    let out = io::stdout().lock();
    match input {
        Some(path) => stream::write_hex(File::open(path)?, out),
        None => stream::write_hex(io::stdin().lock(), out),
    }
}
