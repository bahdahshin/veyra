use veyra::{
    backend::{emit, Mode},
    Program,
};
fn main() {
    for n in 1..=256 {
        let src = format!(
            "fn read(b:[u8;{n}],i:u32)->u8{{let k=i*3+5;get(b,if k<{n}{{k}}else{{k%{n}}})}}"
        );
        let code = emit(&Program::load(&src).unwrap(), Mode::Freestanding).unwrap();
        assert!(code.contains("wrapping_mul") && code.contains("wrapping_add"));
        assert!(code.contains(&format!(">={n}u32")) && code.matches("get_unchecked").count() == 1);
    }
}
