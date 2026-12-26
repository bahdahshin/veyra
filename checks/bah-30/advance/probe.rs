#[cfg(invalid)]
fn invalid(p: &mut Parser) {
    let wanted = &p.peek().text;
    let _ = p.expect(wanted);
}
fn main() {
    let sibling = lex("abc").unwrap();
    let a = &sibling[0].text[..2];
    let b = &sibling[0].text[1..];
    let mut parser = Parser {
        tokens: lex("ab bc a").unwrap(),
        i: 0,
    };
    for (step, wanted) in [a, b, b, "<eof>", "<eof>"].into_iter().enumerate() {
        let got = parser.expect(wanted);
        assert_eq!(got.is_ok(), step != 2);
        if let Ok(token) = got {
            assert_eq!(token.text, wanted);
            assert_ne!(token.text.as_ptr(), wanted.as_ptr());
        }
        assert_eq!(parser.i, (step + 1).min(3));
    }
    assert_eq!((a, b), ("ab", "bc"));
}
