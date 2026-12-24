//! Finite checks of the private scanner against docs/grammar.md.
//! Deliberately recognize whole candidate lexemes, then maximize their length.
use super::{decode_string, lex, Token};
use std::fmt::Write;

fn word(c: char) -> bool {
    matches!(c, 'A'..='Z' | 'a'..='z' | '_')
}

fn integer(s: &str) -> bool {
    ["", "u8", "u32"].iter().any(|suffix| {
        s.strip_suffix(suffix)
            .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
    })
}

fn quoted(s: &str) -> bool {
    let Some(body) = s.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else {
        return false;
    };
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' | '\n' | '\r' => return false,
            '\\' if chars.next().is_none() => return false,
            _ => {}
        }
    }
    true
}

fn terminal(s: &str) -> bool {
    let mut chars = s.chars();
    (chars.next().is_some_and(word) && chars.all(|c| word(c) || c.is_ascii_digit()))
        || integer(s)
        || quoted(s)
        || "-> == != <= >= && || ( ) { } [ ] , ; : + - * / % < > = !"
            .split_whitespace()
            .any(|p| p == s)
}

fn trivia(s: &str) -> bool {
    matches!(s, "\t" | "\n" | "\x0c" | "\r" | " ")
        || (s.starts_with("//") && !s.contains('\n'))
}

fn oracle(mut s: &str) -> Option<Vec<&str>> {
    let mut tokens = Vec::new();
    while !s.is_empty() {
        let (head, rest) = s.char_indices().rev().map(|(i, c)| s.split_at(i + c.len_utf8()))
            .find(|(t, _)| trivia(t) || terminal(t))?;
        if !trivia(head) {
            tokens.push(head);
        }
        s = rest;
    }
    tokens.push("<eof>");
    Some(tokens)
}

fn compare(s: &str) {
    let actual = lex(s);
    let texts = actual.as_ref().ok().map(|ts| {
        ts.iter().map(|t| t.text.as_str()).collect::<Vec<_>>()
    });
    assert_eq!(texts, oracle(s), "{s:?}");
}

#[test]
fn ascii_pairs_and_boundaries() {
    compare("");
    for a in 0..=127u8 {
        compare(&char::from(a).to_string());
        for b in 0..=127u8 {
            compare(std::str::from_utf8(&[a, b]).unwrap());
        }
        for prefix in ["1u", "1u3", "00u8", "0u32", "a9_", "π", "//é\r", "\"λ\\"] {
            compare(&format!("{prefix}{}\"\nx", char::from(a)));
        }
    }
}

#[test]
fn every_unicode_scalar_in_comments_and_raw_strings() {
    let mut raw = String::new();
    let mut comment = String::from("//");
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        if c != '\n' {
            comment.push(c);
        }
        if c >= ' ' && !matches!(c, '"' | '\\') {
            raw.push(c);
        }
        if !c.is_ascii() {
            assert!(lex(c.encode_utf8(&mut [0; 4])).is_err(), "{c:?}");
        }
    }
    // Append a word to check the boundary and the scalar column after the quote.
    let tokens = lex(&format!("{comment}\n\"{raw}\"x")).unwrap();
    assert_eq!(tokens.len(), 3);
    assert_eq!(decode_string(&tokens[0]).unwrap(), raw);
    assert_eq!(tokens[1].text, "x");
    assert_eq!((tokens[1].line, tokens[1].column), (2, raw.chars().count() + 3));
    assert_eq!(tokens[2].text, "<eof>");
}

#[test]
fn utf16_escape_inverse_and_lone_surrogates() {
    // Rust's encoder supplies the independent inverse. Include every valid pair.
    let mut text = String::from("\"");
    let mut expected = String::new();
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        expected.push(c);
        for unit in c.encode_utf16(&mut [0; 2]) {
            write!(text, "\\u{unit:04X}").unwrap();
        }
    }
    text.push('"');
    let tokens = lex(&text).unwrap();
    assert_eq!(tokens.len(), 2);
    assert_eq!(decode_string(&tokens[0]).unwrap(), expected);
    for unit in 0xd800..=0xdfff {
        let token = Token {
            text: format!("\"\\u{unit:04x}\""),
            ..Token::default()
        };
        assert!(decode_string(&token).is_err(), "{unit:x}");
    }
}

#[test]
fn single_ascii_escape() {
    for byte in 0..=127u8 {
        let c = char::from(byte);
        let expected = match c {
            '"' | '\\' | '/' => Some(c),
            'b' => Some('\x08'),
            'f' => Some('\x0c'),
            'n' => Some('\n'),
            'r' => Some('\r'),
            't' => Some('\t'),
            _ => None, // includes an incomplete Unicode escape
        };
        let tokens = lex(&format!("\"\\{c}\"")).unwrap();
        assert_eq!(decode_string(&tokens[0]).ok(), expected.map(|x| x.to_string()));
    }
}

#[test]
fn cursor_reborrows_and_owned_results() {
    for source in ["", "first", "first second"] {
        let mut parser = super::Parser {
            tokens: lex(source).unwrap(),
            i: 0,
        };
        let mut retained = Vec::new();
        let last = parser.tokens.len() - 1;
        for step in 0..=last + 2 {
            let index = step.min(last);
            let expected = &parser.tokens[index];
            assert!(std::ptr::eq(parser.peek(), expected));
            assert!(std::ptr::eq(parser.peek(), parser.peek()));
            let diagnostic = super::syntax(parser.peek(), "cursor test");
            let mut popped = parser.pop();
            popped.text.push('!');
            assert_eq!(parser.tokens[index].text, diagnostic.token.text);
            assert_eq!(parser.i, (index + 1).min(last));
            retained.push((popped, diagnostic.token));
        }
        drop(parser);
        for (mut popped, saved) in retained {
            assert_eq!(popped.text.pop(), Some('!'));
            assert_eq!(popped.text, saved.text);
            assert_eq!((popped.line, popped.column), (saved.line, saved.column));
        }
    }
}

#[test]
fn maximal_matches_across_token_boundaries() {
    let mut edges: Vec<_> = "-> == != <= >= && || ( ) { } [ ] , ; : + - * / % < > = !"
        .split_whitespace()
        .collect();
    // Include unfinished double punctuation, decimal suffix prefixes,
    // quoted slashes, and trivia that can absorb the following lexeme.
    edges.extend([
        "&", "|", "a", "_9", "0", "08", "1u", "1u3", "u8", "u32", "8", "2",
        "0u8", "0u32", "//", "//λ\r", "\"//\"", "\"λ\"", "π",
    ]);
    for left in &edges {
        for right in &edges {
            for gap in ["", " ", "\t", "\r", "\n", "\x0c", "\x0b", "//λ\r\n"] {
                compare(&format!("{left}{gap}{right}"));
            }
        }
    }
}

#[test]
fn quoted_escape_consumes_one_scalar_before_the_next_delimiter() {
    // The byte scanner skips one byte after a backslash. No UTF-8
    // continuation byte can independently close or escape the quote.
    let mut source = String::new();
    for c in (128..=0x10ffff).filter_map(char::from_u32) {
        source.clear();
        source.push_str("\"\\");
        source.push(c);
        source.push_str("\"x");
        let tokens = lex(&source).unwrap();
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0].text, source[..source.len() - 1]);
        assert_eq!((tokens[1].text.as_str(), tokens[1].column), ("x", 5));
        assert!(decode_string(&tokens[0]).is_err(), "{c:?}");
    }
}
