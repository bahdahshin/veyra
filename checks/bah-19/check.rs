fn skip(bytes: &[u8]) -> (usize, usize, usize) {
    let (mut i, mut line, mut col, mut in_comment) = (0, 1, 1, false);
    while let Some(&b) = bytes.get(i) {
        if in_comment && b != b'\n' {
            i += 1;
            col += 1;
            continue;
        }
        in_comment = false;
        if b == b'\n' {
            line += 1;
            col = 1;
        } else if b.is_ascii_whitespace() {
            col += 1
        } else if matches!(bytes.get(i..i + 2), Some(b"//")) {
            in_comment = true;
            col += 1
        } else {
            break;
        }
        i += 1;
    }
    (i, line, col)
}
#[test]
fn all_scalars() {
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = format!("//{ch}\n!");
        let line = if ch == '\n' { 3 } else { 2 };
        assert_eq!(skip(s.as_bytes()), (s.len() - 1, line, 1));
    }
}
#[test]
fn resume_at_exact_diagnostic() {
    let parts = [
        "",
        " ",
        "\r",
        "\n",
        "\t",
        "//\n",
        "//a\r\n",
        "//🙂\n",
        "//\0\n",
        "//界\n  ",
    ];
    for a in parts {
        for b in parts {
            for c in parts {
                let s = format!("{a}{b}{c}@");
                let (i, line, col) = skip(s.as_bytes());
                assert_eq!(i, s.len() - 1);
                let err = veyra::parse(&s).unwrap_err();
                assert_eq!((err.token.line, err.token.column), (line, col));
            }
        }
    }
}
