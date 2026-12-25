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
