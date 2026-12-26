fn main() {
    let mut text = (0..=127u8).map(char::from).collect::<String>();
    text.push_str("\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}");
    // Cross the line writer buffer so /dev/full fails during the write.
    text.push_str(&"\n".repeat(4096));
    let body = text
        .encode_utf16()
        .map(|c| format!("\\u{c:04X}"))
        .collect::<String>();
    std::fs::write("expected", text).unwrap();
    let src = format!("fn main()->unit{{print(\"{body}\")}}");
    std::fs::write("plain.vy", &src).unwrap();
    std::fs::write("proof.vy", format!("{src}\nproof erased(b:bool){{b==b}}")).unwrap();
}
