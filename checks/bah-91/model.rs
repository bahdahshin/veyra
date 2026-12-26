use veyra::{
    backend::{emit, Mode},
    parse, verify, Program,
};
#[test]
fn erasure_respects_coordinates_and_keeps_guards() {
    let source = |extra: &str| {
        format!("fn read(i:u32)->u8{{get([9u8],i)}}\n{extra}\nfn main()->u32{{if read(0)==9u8{{1}}else{{0}}}}")
    };
    let plain = Program::load(&source("")).unwrap();
    let annotated = Program::load(&source(
        "proof safe(x:u8){ get([x,x],1)==x && read(0)==9u8 }",
    ))
    .unwrap();
    assert_eq!(annotated.reports.len(), 1);
    for mode in [Mode::Hosted, Mode::Freestanding] {
        let code = emit(&annotated, mode).unwrap();
        assert_eq!(code, emit(&plain, mode).unwrap());
        assert!(code.contains(">=1u32"));
        assert!(!code.contains("VyBuf2"));
    }
}
#[test]
fn totality_and_purity() {
    let guarded = "proof safe(x:u8){x==0u8 || x/x==1u8}";
    let defs = parse(guarded).unwrap();
    assert!(verify(&defs, 1).unwrap_err().message.contains("budget"));
    assert!(Program::load(guarded).is_ok());
    for src in [
        "proof unsafe_order(x:u8){x/x==1u8 || x==0u8}",
        "proof output(){true || print(\"bad\")}",
        "fn looped()->bool{looped()} proof p(){looped()}",
        "fn main()->unit{print(\"text\")} proof p(){true || main()}",
    ] {
        assert!(Program::load(src).is_err(), "{src}");
    }
}
