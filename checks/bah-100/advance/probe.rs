fn valid(data: &[u8]) -> bool {
    if data.len() < 176 || &data[..7] != b"\x7fELF\x02\x01\x01" {
        return false;
    }
    let read = |i: usize| u64::from_le_bytes(data[i..i + 8].try_into().unwrap());
    if read(16) != 0x1003e0002
        || read(24) != 0x200000
        || read(32) != 64
        || read(52) & 0xffffffffffff != 0x000200380040
    {
        return false;
    }
    let mut end = 0x200000;
    for (p, flags) in [(64, 5u64), (120, 6)] {
        let off = read(p + 8);
        let va = read(p + 16);
        let filesz = read(p + 32);
        let memsz = read(p + 40);
        if read(p) != 1 + (flags << 32)
            || read(p + 24) != va
            || read(p + 48) != 4096
            || va % 4096 != 0
            || off % 4096 != 0
            || va < end
            || filesz > memsz
            || off
                .checked_add(filesz)
                .is_none_or(|v| v > data.len() as u64)
        {
            return false;
        }
        if p == 64 && (va != 0x200000 || filesz == 0 || filesz != memsz) {
            return false;
        }
        if p == 120 && (filesz != 0 || memsz < 16384 + 16 || memsz % 16 != 0) {
            return false;
        }
        let Some(next) = va.checked_add(memsz) else {
            return false;
        };
        if next > 0x210000 {
            return false;
        }
        end = next;
    }
    true
}
fn main() {
    let image = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    assert!(valid(&image));
    for (at, bad) in [(24, 1), (68, 7), (124, 7), (144, 1), (161, 0), (111, 255)] {
        let mut copy = image.clone();
        copy[at] = bad;
        assert!(!valid(&copy), "offset {at}");
    }
    for n in 0..=4096 {
        assert!(!valid(&image[..n]));
    }
}
