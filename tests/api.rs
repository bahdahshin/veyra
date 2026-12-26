use veyra::{
    backend::{emit, Mode},
    Program,
};

#[test]
fn core_api_proofs_and_boundary_calls() {
    let source = concat!(
        include_str!("../library/core/bytes.vy"),
        r#"
proof core_client() {
    let pair = map_pair(ascii_upper, [97u8, 122u8]);
    pair_at_or(pair, 0u32, 0u8) == 65u8 &&
    pair_at_or(pair, 1u32, 0u8) == 90u8 &&
    pair_at_or(pair, 2u32, 9u8) == 9u8 &&
    pair_at_or(pair, 4294967295u32, 7u8) == 7u8 &&
    ascii_upper(96u8) == 96u8 && ascii_upper(123u8) == 123u8 &&
    ascii_upper(255u8) == 255u8 &&
    join_nibbles(255u8, 16u8) == 240u8 &&
    get(divide_byte(1u8, 2u8), 0u32) == 1u8 &&
    get(divide_byte(1u8, 0u8), 0u32) == 0u8
}
fn main()->u32{0u32}
"#
    );
    let checked = Program::load(source).unwrap();
    assert_eq!(checked.reports.len(), 4);
    for (r, count) in checked.reports.iter().zip([256, 256, 65536, 1]) {
        assert!(r.contains(&format!(", {count} cases;")), "{r}");
    }
    for mode in [Mode::Hosted, Mode::Freestanding] {
        let code = emit(&checked, mode).unwrap();
        assert!(code.contains("vy_fn_map_pair"));
        assert!(!code.contains("quotient_contract"));
    }
}
