// The caller owns both streams. Propagate errors, including delayed flush errors.
use std::io::{self, Read, Write};

pub fn write_hex(mut input: impl Read, mut output: impl Write) -> io::Result<()> {
    let mut bytes = [0u8; 1024];
    let mut formatted = [0u8; 2048];
    loop {
        let count = match input.read(&mut bytes) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if count == 0 {
            break;
        }
        for (byte, pair) in bytes[..count].iter().zip(formatted.chunks_exact_mut(2)) {
            pair.copy_from_slice(&formatter::vy_fn_hex_byte(*byte).data);
        }
        output.write_all(&formatted[..count * 2])?;
    }
    output.flush()
}
