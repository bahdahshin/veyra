// States 0..3 count ordinary continuation bytes. 4..7 narrow the next byte.
fn step(state: usize, byte: u8) -> Option<usize> {
    match (state, byte) {
        (0, 0..=0x7f) => Some(0),
        (0, 0xc2..=0xdf) => Some(1),
        (0, 0xe0) => Some(4),
        (0, 0xe1..=0xec | 0xee..=0xef) => Some(2),
        (0, 0xed) => Some(5),
        (0, 0xf0) => Some(6),
        (0, 0xf1..=0xf3) => Some(3),
        (0, 0xf4) => Some(7),
        (1..=3, 0x80..=0xbf) => Some(state - 1),
        (4, 0xa0..=0xbf) | (5, 0x80..=0x9f) => Some(1),
        (6, 0x90..=0xbf) | (7, 0x80..=0x8f) => Some(2),
        _ => None,
    }
}
fn main() {
    let mut counts = [0u64; 4];
    for c in char::MIN..=char::MAX {
        let mut buf = [0; 4];
        let bytes = c.encode_utf8(&mut buf).as_bytes();
        assert_eq!(std::str::from_utf8(bytes).unwrap().chars().next(), Some(c));
        let mut state = 0;
        for (i, &b) in bytes.iter().enumerate() {
            state = step(state, b).unwrap();
            assert_eq!(state == 0, i + 1 == bytes.len());
        }
        counts[bytes.len() - 1] += 1;
    }
    assert_eq!(counts, [128, 1920, 61440, 1048576]);
    let mut paths = [0u64; 8];
    paths[0] = 1;
    for count in counts {
        let mut next = [0u64; 8];
        for (state, n) in paths.into_iter().enumerate() {
            for b in 0..=255 {
                if let Some(dst) = step(state, b) {
                    next[dst] += n;
                }
            }
        }
        assert_eq!(next[0], count);
        next[0] = 0; // Never extend a complete scalar.
        paths = next;
    }
    assert_eq!(paths, [0; 8]);
    for invalid in [
        &[0xc0, 0x80][..],
        &[0xed, 0xa0, 0x80],
        &[0xf4, 0x90, 0x80, 0x80],
        &[0xe2, 0x82],
    ] {
        assert_ne!(invalid.iter().copied().try_fold(0, step), Some(0));
    }
}
