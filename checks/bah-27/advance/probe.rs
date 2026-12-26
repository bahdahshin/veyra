fn main() {
    for n in [0, 1, 15, 16, 257] {
        let v = std::hint::black_box(vec![0xA5u8; n]);
        let copy = v.clone();
        assert_eq!(std::mem::size_of_val(&copy), 24);
        assert_eq!(std::mem::align_of_val(&copy), 8);
        assert_eq!(copy, v);
        assert_eq!(copy.len(), n);
    }
}
