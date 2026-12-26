use veyra::{
    backend::{emit, Mode},
    Program,
};
fn lower(n: usize, id: usize) -> String {
    if n == 0 {
        return "p1".into();
    }
    let a = id + 1;
    let b = lower(n - 1, id + 2);
    format!(
        "{{ let v{id}:extern \"C\" fn(VyBuf2) -> VyBuf2=p0;\nlet v{a}:VyBuf2={b};\nv{id}(v{a}) }}"
    )
}
fn main() {
    let mut arg = String::from("b");
    for n in 1..=32 {
        arg = format!("f({arg})");
        let s = format!("fn nested(f:fn([u8;2])->[u8;2],b:[u8;2])->u8{{get({arg},1)}}");
        let emit_one = |src: &str| emit(&Program::load(src).unwrap(), Mode::Freestanding).unwrap();
        let text = emit_one(&s);
        assert_eq!(text, emit_one(&(s + "\nproof identity(x:u8){x==x}")));
        let rhs = lower(n, 2);
        let expected = format!(
            r#"pub extern "C" fn vy_fn_nested(p0:extern "C" fn(VyBuf2) -> VyBuf2,p1:VyBuf2) -> u8 {{ {{ let v0={rhs}; let v1:u32=1u32; if v1>=2u32 {{ unsafe {{ veyra_trap(1u32,46u32) }}; }} unsafe {{ *v0.data.get_unchecked(v1 as usize) }} }} }}
"#
        );
        let ok =
            |code: &str| code.ends_with(&expected) && code.matches("get_unchecked").count() == 1;
        assert!(ok(&text));
        assert!(!ok(&text.replace("v1:u32=1u32", "v1:u32=0u32")));
        if n > 1 {
            assert!(!ok(&text
                .replace("v2(v3)", "v4(v3)")
                .replace("v4(v5)", "v2(v5)")));
        }
        if n == 32 {
            std::fs::write("nested.rs", text).unwrap();
        }
    }
}
