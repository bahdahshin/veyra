use veyra::{parse, Kind};
fn decode(text: &str) -> Option<String> {
    let s = format!(
        r#"// π
fn main()->unit{{print("{text}")}}"#
    );
    let defs = parse(&s).ok()?;
    let Kind::Print(x) = &defs[0].body.kind else {
        panic!()
    };
    Some(x.clone())
}
fn main() {
    for c in 0..32u32 {
        assert_eq!(
            decode(&format!("\\u{c:04x}")).unwrap(),
            char::from_u32(c).unwrap().to_string()
        );
    }
    for k in 0..1024u32 {
        let h = 0xd800 + k;
        let l = 0xdc00 + k;
        for invalid in [
            format!("\\u{h:04x}"),
            format!("\\u{l:04x}"),
            format!("\\u{l:04x}\\u{h:04x}"),
            format!("\\u{h:04x}\\u0041"),
        ] {
            assert!(decode(&invalid).is_none());
        }
        for (a, b) in [(h, 0xdc00), (h, 0xdfff), (0xd800, l), (0xdbff, l)] {
            let expected = 0x10000 + ((a - 0xd800) << 10) + (b - 0xdc00);
            assert_eq!(
                decode(&format!("\\u{a:04X}\\u{b:04x}")).unwrap(),
                char::from_u32(expected).unwrap().to_string()
            );
        }
    }
}
