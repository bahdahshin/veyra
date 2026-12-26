fn valid(linear: bool, blocks: usize, offset: usize) -> bool {
    let (words, out) = if linear { (21, 15) } else { (262, 131) };
    let mut seen = vec![false; out];
    for block in 0..blocks {
        for lane in 0..64 {
            let i = if linear { lane } else { block * 64 + lane };
            if i >= out {
                continue;
            }
            let reads = if linear {
                vec![
                    8 * (i / 5),
                    8 * (i / 5) + 4,
                    24 + 4 * (i % 5),
                    44 + 4 * (i % 5),
                    64 + 4 * (i % 5),
                ]
            } else {
                vec![4 * i, 524 + 4 * i]
            };
            if reads.iter().any(|x| x % 4 != 0 || x + 4 > 4 * words) {
                return false;
            }
            let dest = offset + 4 * i;
            if dest % 4 != 0 || dest < 4 * words || dest + 4 > 4 * (words + out) {
                return false;
            }
            if std::mem::replace(&mut seen[dest / 4 - words], true) {
                return false;
            }
        }
    }
    seen.into_iter().all(|x| x)
}
#[test]
fn footprints() {
    let p = std::fs::read_to_string("checks/bah-109/device.ptx").unwrap();
    for token in [
        "%r2, 131;",
        "%r0, 15;",
        "%a2+1048",
        "%a6+84",
        "%a2+524",
        "%a5+24",
        "%a5+44",
        "%a5+64",
    ] {
        assert!(p.contains(token))
    }
    assert!(valid(true, 1, 84) && valid(false, 3, 1048));
    assert!(!valid(true, 2, 84) && !valid(false, 2, 1048));
    assert!(!valid(true, 1, 88) && !valid(false, 3, 1044));
}
