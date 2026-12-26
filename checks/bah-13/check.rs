use std::{fs, process::Command};
use veyra::{
    backend::{emit, Mode},
    Program,
};

#[test]
fn external_and_generated_callbacks() {
    let p = Program::load(
        "
        fn swap(x:[u8;2])->[u8;2]{[get(x,1),get(x,0)]}
        fn update(x:[u8;2])->[u8;2]{[get(x,0)+get(x,1),get(x,1)]}
        fn pick(a:fn([u8;2])->[u8;2],b:fn([u8;2])->[u8;2],flag:bool)->fn([u8;2])->[u8;2]{
            if flag {a} else {b}
        }
        fn apply(flag:bool,x:[u8;2],a:fn([u8;2])->[u8;2],b:fn([u8;2])->[u8;2])->[u8;2]{
            let chosen=pick(a,b,flag);
            let first=chosen(x);
            [get(first,0),get(x,0)]
        }
        fn main()->u32{0}
    ",
    )
    .unwrap();
    let exe = std::env::current_exe().unwrap();
    let tmp = exe.parent().unwrap();
    fs::write(tmp.join("caller.rs"),r#"
use generated::*;
type Pair=extern "C" fn(VyBuf2)->VyBuf2;
#[no_mangle]
pub extern "C" fn veyra_trap(_:u32,_:u32)->! {std::process::exit(70)}
extern "C" fn update(mut p: VyBuf2)->VyBuf2 {
    p.data[0]=p.data[0].wrapping_add(p.data[1]);
    p
}
extern "C" fn swap(mut p: VyBuf2)->VyBuf2 {
    p.data.swap(0,1);
    p
}
extern "C" fn unselected(_:VyBuf2)->VyBuf2 {std::process::exit(71)}
fn main() {
    let apply:extern "C" fn(bool,VyBuf2,Pair,Pair)->VyBuf2=vy_fn_apply;
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            let input=VyBuf2 {data:[a,b]};
            for flag in [false,true] {
                let expected=if flag {b} else {((a as u16+b as u16)%256) as u8};
                for (swap,update) in [(swap as Pair,update as Pair),
                                      (vy_fn_swap as Pair,vy_fn_update as Pair)] {
                    let (left,right)=if flag {(swap,unselected as Pair)}else{(unselected as Pair,update)};
                    let result=apply(flag,input,left,right);
                    assert_eq!(result.data,[expected,a]);
                    assert_eq!(input.data,[a,b]);
                }
            }
        }
    }
}
"#).unwrap();
    for mode in [Mode::Hosted, Mode::Freestanding] {
        fs::write(tmp.join("generated.rs"), emit(&p, mode).unwrap()).unwrap();
        for args in [
            &["--crate-type=rlib", "generated.rs"][..],
            &[
                "--extern",
                "generated=libgenerated.rlib",
                "caller.rs",
                "-o",
                "caller",
            ],
        ] {
            assert!(Command::new("rustc")
                .current_dir(tmp)
                .args(["--edition=2021", "-O"])
                .args(args)
                .status()
                .unwrap()
                .success());
        }
        assert!(Command::new(tmp.join("caller")).status().unwrap().success());
    }
}
