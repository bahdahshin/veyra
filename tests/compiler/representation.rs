//! O5: inspect the actual generated declarations, then use them from
//! a separately compiled caller. No mirrored struct or unsafe cast.
use super::{accepts, compile_buffer_caller, emit, ok, Mode, Temp};
use std::fmt::Write;
use std::fs;
use std::process::Command;

fn list(n: usize, item: impl Fn(usize) -> String) -> String {
    (0..n).map(item).collect::<Vec<_>>().join(",")
}

fn fixture() -> String {
    let mut source = String::new();
    for n in 1..=256 {
        let params = list(n, |i| format!("x{i}:u8"));
        let elements = list(n, |i| format!("x{i}"));
        writeln!(source, "fn pack{n}({params})->[u8;{n}]{{[{elements}]}}").unwrap();
        writeln!(source, "fn id{n}(b:[u8;{n}])->[u8;{n}]{{b}}").unwrap();
    }
    source.push_str("fn main()->u32{0}");
    source
}

fn check_emission(code: &str) {
    assert_eq!(code.matches("pub struct VyBuf").count(), 256);
    let mut next = 0;
    for n in 1..=256 {
        let layout = format!(
            "#[repr(C)]\n#[derive(Clone,Copy)]\npub struct VyBuf{n} {{ pub data:[u8;{n}] }}"
        );
        assert!(code.contains(&layout), "layout of VyBuf{n}");
        // Each symbolic input p_i must feed field element i exactly once.
        let params = list(n, |i| format!("p{i}:u8"));
        let mut body = format!("pub extern \"C\" fn vy_fn_pack{n}({params}) -> VyBuf{n} {{ {{ ");
        for i in 0..n {
            writeln!(body, "let v{}:u8=p{i};", next + i).unwrap();
        }
        let elements = list(n, |i| format!("v{}", next + i));
        write!(body, "VyBuf{n} {{ data:[{elements}] }} }} }}").unwrap();
        assert!(code.contains(&body), "element mapping of VyBuf{n}");
        next += n;
    }
}

fn caller() -> String {
    let mut code =
        String::from("use generated::*;\nuse std::mem::{align_of, offset_of, size_of};\n");
    for n in 1..=256 {
        let args = list(n, |i| format!("bytes[{i}]"));
        writeln!(
            code,
            r#"
const _: () = {{
    assert!(size_of::<VyBuf{n}>() == {n});
    assert!(align_of::<VyBuf{n}>() == 1);
    assert!(offset_of!(VyBuf{n}, data) == 0);
}};
fn check{n}(bytes: &[u8;256]) {{
    let original = vy_fn_pack{n}({args});
    let id: extern "C" fn(VyBuf{n}) -> VyBuf{n} = vy_fn_id{n};
    let mut returned = id(original);
    let data: &[u8;{n}] = &returned.data;
    assert_eq!(data.as_slice(), &bytes[..{n}]);
    returned.data[0] ^= 255;
    assert_eq!(original.data.as_slice(), &bytes[..{n}]);
}}"#
        )
        .unwrap();
    }
    // Rotate distinct bytes so each position sees all 256 possible values.
    code.push_str("fn main() { for seed in 0..=255u8 {\n");
    code.push_str("let bytes = std::array::from_fn(|i| seed.wrapping_add(i as u8));\n");
    for n in 1..=256 {
        writeln!(code, "check{n}(&bytes);").unwrap();
    }
    code.push_str("} }");
    code
}

pub(super) fn check_all_lengths() {
    let program = accepts(&fixture());
    let tmp = Temp::new();
    fs::write(tmp.0.join("caller.rs"), caller()).unwrap();
    for mode in [Mode::Hosted, Mode::Freestanding] {
        let code = emit(&program, mode).unwrap();
        check_emission(&code);
        let bin = compile_buffer_caller(&tmp.0, &code);
        ok(&Command::new(bin).output().unwrap());
    }
}

#[test]
fn generated_composition_preserves_choice_and_order() {
    let source = include_str!("../../library/composition/pipeline.vy");
    let program = accepts(source);
    assert_eq!(program.reports.len(), 1);
    assert!(program.reports[0].contains(", 2048 cases;"));
    // These functions do not commute. Reversing calls must invalidate the proof.
    let reversed = source.replace("f(g(x))", "g(f(x))");
    assert!(veyra::Program::load(&reversed)
        .unwrap_err()
        .to_string()
        .contains("proof 'nested_selection' false"));
    let tmp = Temp::new();
    fs::write(
        tmp.0.join("caller.rs"),
        r#"
use generated::*;
type Unary = extern "C" fn(u8) -> u8;
type Select = extern "C" fn(bool) -> Unary;
type Compose = extern "C" fn(Unary, Unary, u8) -> u8;
type Dispatch = extern "C" fn(Select, bool, u8) -> u8;
extern "C" fn step(x: u8) -> u8 { x.wrapping_add(1) }
extern "C" fn scale(x: u8) -> u8 { x.wrapping_add(x) }
extern "C" fn oracle(flag: bool) -> Unary { if flag { scale } else { step } }
fn main() {
    let choose: Select = vy_fn_choose;
    let dispatch: Dispatch = vy_fn_dispatch;
    let compose: Compose = vy_fn_compose_at;
    for mask in 0..8 {
        let (a,b,c)=(mask & 4 != 0,mask & 2 != 0,mask & 1 != 0);
        let (f,g,h) = (choose(a),choose(b),choose(c));
        for x in 0..=u8::MAX {
            let expected = oracle(a)(oracle(b)(oracle(c)(x)));
            assert_eq!(compose(f,g,h(x)),expected);
            assert_eq!(f(compose(g,h,x)),expected);
            assert_eq!(compose(oracle(a),oracle(b),oracle(c)(x)),expected);
            assert_eq!(dispatch(choose,a,x),oracle(a)(x));
            assert_eq!(dispatch(oracle,a,x),oracle(a)(x));
        }
    }
}
"#,
    )
    .unwrap();
    for mode in [Mode::Hosted, Mode::Freestanding] {
        let code = emit(&program, mode).unwrap();
        assert!(!code.contains("nested_selection"));
        let bin = compile_buffer_caller(&tmp.0, &code);
        ok(&Command::new(bin).output().unwrap());
    }
}
