use std::fmt::Write;
fn main() {
    let mut vy = String::new();
    let mut caller = String::from("fn main(){\n");
    for n in 1..=256 {
        writeln!(vy, "fn copy{n}(b:[u8;{n}])->[u8;{n}]{{b}}").unwrap();
        writeln!(
            caller,
            r#"{{
#[derive(Copy,Clone)]
#[repr(C)] struct Bytes([u8;{n}]);
extern "C" {{ fn vy_fn_copy{n}(x:Bytes)->Bytes; }}
assert_eq!(std::mem::size_of::<Bytes>(),{n});
assert_eq!(std::mem::align_of::<Bytes>(),1);
for seed in [0u8,1,127,255] {{
let initial=std::array::from_fn(|i|(i as u8).wrapping_add(seed));
let x=Bytes(initial);
// The linked function has a matching repr(C) signature.
let y=unsafe{{vy_fn_copy{n}(x)}};
assert_eq!(y.0,initial);
assert_eq!(x.0,initial);
}}
}}"#
        )
        .unwrap();
    }
    std::fs::write("a.vy", vy).unwrap();
    caller.push_str("}\n");
    std::fs::write("caller.rs", caller).unwrap();
}
