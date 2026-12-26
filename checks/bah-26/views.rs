fn inspect(s: &String) {
    let data = s.as_bytes();
    assert_eq!(s.as_ptr(), data.as_ptr());
    assert_ne!(data.as_ptr().addr(), 0);
    assert!(data.len() <= s.capacity());
    assert_eq!(data.get(data.len()), None);
    assert_eq!(std::str::from_utf8(data), Ok(s.as_str()));
}
fn main() {
    let mut s = String::new();
    assert_eq!(s.capacity(), 0);
    inspect(&s);
    s.reserve(8);
    inspect(&s);
    s.push_str("λ\0🦀");
    inspect(&s);
    s.clear();
    assert!(s.capacity() >= 8);
    inspect(&s);
    inspect(&s.clone());
}
