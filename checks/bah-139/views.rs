#[no_mangle]
#[inline(never)]
pub fn view(text: &str, a: usize, b: usize) -> Option<&str> {
    text.get(a..b)
}

#[no_mangle]
#[inline(never)]
pub fn copy(s: &String) -> String {
    s.clone()
}

fn main() {
    for text in ["", "ASCII", "aé中🐳"] {
        for a in 0..=text.len()+1 {
            for b in 0..=text.len()+1 {
                let expected = text.as_bytes().get(a..b)
                    .and_then(|s| std::str::from_utf8(s).ok())
                    .filter(|_| text.is_char_boundary(a));
                let got = view(text, a, b);
                assert_eq!(got, expected);
                if let Some(value) = got {
                    assert_eq!(value.as_ptr(), text.as_ptr().wrapping_add(a));
                    let owned = value.to_owned();
                    let clone = copy(&owned);
                    assert_eq!(clone, owned);
                    if !value.is_empty() {
                        assert_ne!(clone.as_ptr(), owned.as_ptr());
                    }
                }
            }
        }
    }
}
