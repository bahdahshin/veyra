fn main() {
    let pieces = [
        "", "fn", "x", "0", "u8", "/", "//", "\n", "🙂", "é", "\"", "\\", " ", "\r", "=", "!", "(",
        ")",
    ];
    for a in pieces {
        for b in pieces {
            for c in pieces {
                let s = format!("{a}{b}{c}");
                assert_eq!(original::scan(&s), current::scan(&s), "{s:?}");
            }
        }
    }
    std::fs::write("a", "x").unwrap();
    std::fs::write("copy", "x").unwrap();
    std::fs::hard_link("a", "hard").unwrap();
    std::os::unix::fs::symlink("a", "sym").unwrap();
    for (name, expected) in [
        ("a", true),
        ("./a", true),
        ("sym", true),
        ("hard", true),
        ("copy", false),
        ("missing", false),
    ] {
        for alias in [original::same_file, current::same_file] {
            assert_eq!(alias("a".as_ref(), name.as_ref()), expected);
        }
    }
}
