#[cfg(invalid)]
fn invalid(p: &mut Parser) {
    let active = p.peek();
    p.pop();
    std::hint::black_box(active);
}
fn main() {
    for count in [0, 1, 7, 64, 257] {
        let tokens = lex(&"token ".repeat(count)).unwrap();
        let original = tokens.clone();
        let mut p = Parser { tokens, i: 0 };
        let mut saved = Vec::new();
        for step in 0..count + 3 {
            p = std::hint::black_box(p);
            let idx = step.min(count);
            assert!(std::ptr::eq(p.peek(), &p.tokens[idx]));
            let mut t = p.pop();
            assert_eq!(t.text, original[idx].text);
            assert_eq!(p.i, (idx + 1).min(count));
            t.text.replace_range(..1, "X");
            saved.push(t);
        }
        drop(p.pop());
        for (a, b) in original.iter().zip(&p.tokens) {
            assert_eq!(a.text, b.text);
        }
        drop(p);
        assert!(saved.iter().all(|t| t.text.starts_with('X')));
    }
}
