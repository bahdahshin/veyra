fn main() {
    let mut count = 0;
    let mut input = String::with_capacity(16);
    for scalar in '\u{80}'..=char::MAX {
        input.clear();
        input.push('"');
        input.push(scalar);
        input.push_str("\"+");
        let tokens = lex(&input).unwrap();
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0].text, &input[..input.len() - 1]);
        assert_eq!(tokens[1].text, "+");
        assert_eq!(tokens[1].column, 4);
        input.clear();
        input.push_str("//");
        input.push(scalar);
        input.push_str("\nx");
        let tokens = lex(&input).unwrap();
        assert_eq!(
            (tokens[0].text.as_str(), tokens[0].line, tokens[0].column),
            ("x", 2, 1)
        );
        input.clear();
        input.push('x');
        input.push(scalar);
        assert!(lex(&input).is_err());
        count += 1;
    }
    assert_eq!(count, 0x110000 - 0x800 - 0x80);
}
