fn ranges(s: &String) {
    let mut empty = 0;
    for start in 0..=s.len() {
        for end in start..=s.len() {
            let view = s.get(start..end);
            assert_eq!(
                view.is_some(),
                s.is_char_boundary(start) && s.is_char_boundary(end)
            );
            if let Some(v) = view {
                let bytes = v.as_bytes();
                assert_eq!(bytes.as_ptr(), s.as_ptr().wrapping_add(start));
                assert!(!bytes.as_ptr().is_null());
                assert_eq!(bytes.len(), end - start);
                assert_eq!(std::str::from_utf8(bytes), Ok(v));
                if start == end {
                    empty += 1;
                    assert!(bytes.first().is_none());
                    assert_eq!(bytes.get(..1), None);
                }
            }
        }
    }
    assert_eq!(empty, s.chars().count() + 1);
}
fn main() {
    let mut s = String::new();
    assert_eq!(s.capacity(), 0);
    ranges(&s);
    s.push_str("a\0λ中🚀");
    ranges(&s);
    s.clear();
    assert!(s.capacity() > 0);
    ranges(&s);
    ranges(&s.clone());
}
