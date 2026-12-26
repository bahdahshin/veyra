use super::{accepts, cli, emit, fs, ok, path, Mode, Temp};

#[test]
fn emission_is_byte_stable_across_locations_processes_and_modes() {
    // Use descending lengths, parameter-like and temporary-like identifiers,
    // a Rust keyword and a trap whose location is part of the output.
    let source = "fn type(p0:[u8;32],v0:[u8;2])->u8{get(v0,1)}
                  fn VyBuf2(v0:u32)->u32{v0+1}
                  fn main()->u32{VyBuf2(4)}";
    let checked = accepts(source);
    for mode in [Mode::Hosted, Mode::Freestanding] {
        let reference = emit(&checked, mode).unwrap();
        assert_eq!(reference.matches("pub struct VyBuf2 ").count(), 1);
        assert!(
            reference.find("struct VyBuf2 ").unwrap() < reference.find("struct VyBuf32 ").unwrap()
        );
        assert!(reference.contains("vy_fn_type(p0:VyBuf32,p1:VyBuf2)"));
        assert!(reference.contains("vy_fn_VyBuf2"));
        for input in ["one.vy", "second location.vy"] {
            let temp = Temp::new();
            let src = temp.0.join(input);
            let out = temp.0.join("code.rs");
            fs::write(&src, source).unwrap();
            let mut args = vec!["emit-rust", path(&src), "-o", path(&out)];
            if mode == Mode::Freestanding {
                args.push("--freestanding");
            }
            ok(&cli(&args));
            assert_eq!(fs::read(&out).unwrap(), reference.as_bytes());
        }
    }
}
