use veyra::{
    backend::{emit, Mode},
    Program,
};
fn main() {
    for n in 1..=256 {
        let prefix = format!("fn r(f:fn([u8;{n}],u32)->[u8;{n}],x:[u8;{n}],i:u32)->u8{{");
        let src = format!("{prefix}get(f(x,i),i)}} fn main()->u32{{0}}");
        let p = Program::load(&src).unwrap();
        let proof = Program::load(&format!("{src} proof erased(b:bool){{b || !b}}")).unwrap();
        for mode in [Mode::Hosted, Mode::Freestanding] {
            let code = emit(&p, mode).unwrap();
            assert_eq!(code, emit(&proof, mode).unwrap());
            let col = prefix.len() + 1;
            let trap = match mode {
                Mode::Hosted => format!(
                    r#"{{ eprintln!("veyra runtime: 1:{col}: buffer index out of bounds"); std::process::exit(1) }}"#
                ),
                Mode::Freestanding => format!("unsafe {{ veyra_trap(1u32,{col}u32) }}"),
            };
            let expected = format!(
                r#"#[repr(C)]
#[derive(Clone,Copy)]
pub struct VyBuf{n} {{ pub data:[u8;{n}] }}
#[no_mangle]
pub extern "C" fn vy_fn_r(p0:extern "C" fn(VyBuf{n},u32) -> VyBuf{n},p1:VyBuf{n},p2:u32) -> u8 {{ {{ let v0={{ let v2:extern "C" fn(VyBuf{n},u32) -> VyBuf{n}=p0;
let v3:VyBuf{n}=p1;
let v4:u32=p2;
v2(v3,v4) }}; let v1:u32=p2; if v1>={n}u32 {{ {trap}; }} unsafe {{ *v0.data.get_unchecked(v1 as usize) }} }} }}
"#
            );
            let valid = |s: &str| {
                s.matches(&expected).count() == 1 && s.matches("get_unchecked").count() == 1
            };
            assert!(valid(&code));
            for (a, b) in [
                ("v3,v4", "v4,v3"),
                ("=p0", "=p1"),
                ("v1>=", "v1>"),
                ("if v1", "if false && v1"),
                ("v1 as", "v4 as"),
                ("let v4", "let v3"),
            ] {
                assert!(!valid(&code.replace(a, b)));
            }
        }
    }
}
