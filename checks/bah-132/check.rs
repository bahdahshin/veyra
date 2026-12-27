fn replay(src: &str) -> Result<Vec<Definition>> {
    let tokens = lex(src)?;
    let (mut line, mut col) = (1, 1);
    let mut tail = src;
    let mut spaced = String::new();
    for t in &tokens {
        loop {
            if tail.starts_with("//") {
                let end = tail.find('\n').unwrap_or(tail.len());
                col += end;
                tail = &tail[end..];
            } else if tail.as_bytes().first().is_some_and(u8::is_ascii_whitespace) {
                if tail.starts_with('\n') {
                    line += 1;
                    col = 1
                } else {
                    col += 1
                }
                tail = &tail[1..];
            } else {
                break;
            }
        }
        assert_eq!((line, col), (t.line, t.column));
        if t.text == "<eof>" {
            assert!(tail.is_empty());
            break;
        }
        tail = tail.strip_prefix(&t.text).unwrap();
        col += t.text.chars().count();
        spaced += &t.text;
        spaced += " // λ😀\r\n";
    }
    let mut alt = lex(&spaced)?;
    assert_eq!(tokens.len(), alt.len());
    for (i, (a, b)) in alt.iter_mut().zip(&tokens).enumerate() {
        assert_eq!(a.text, b.text);
        assert_eq!((a.line, a.column), (i + 1, 1));
        (a.line, a.column) = (b.line, b.column);
    }
    let mut p = Parser { tokens: alt, i: 0 };
    let actual = p.program();
    if actual.is_ok() {
        assert_eq!(p.i + 1, p.tokens.len())
    }
    assert_eq!(format!("{actual:?}"), format!("{:?}", parse(src)));
    actual
}
fn main() {
    for file in std::env::args().skip(1) {
        replay(&std::fs::read_to_string(file).unwrap()).unwrap();
    }
    for n in [255, 256, 257] {
        for (body, reason) in [
            (
                format!("{}1{}", "(".repeat(n - 1), ")".repeat(n - 1)),
                "source nesting",
            ),
            (format!("{}1", "let x=1;".repeat(n)), "body exceeds"),
            (
                format!("a{}", "(1, f(2+3*4))".repeat(n)),
                "expression chain",
            ),
        ] {
            let result = replay(&format!("fn r()->u32{{{body}}}//終"));
            if n == 257 {
                assert!(result.unwrap_err().message.contains(reason))
            } else {
                result.unwrap();
            }
        }
    }
    for bad in ["f(1,)", "f(,2)", "g(h(1),k(2)", "a(1,2)+"] {
        assert!(replay(&format!("fn f()->u8{{{bad}}}")).is_err());
    }
    let mut recursive = replay("fn r(x:u32)->u32{r(x)}").unwrap();
    assert!(typecheck(&mut recursive).is_err());
}
