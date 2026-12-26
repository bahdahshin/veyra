mod stages;

use stages::{Binding, Parsed};
use veyra::backend::{emit, Mode};

#[test]
fn links_survive_annotation_and_verification() {
    let source = "fn id(x:u8)->u8{x}
fn get_byte(b:[u8;1])->u8{let f=id; f(get(b,0))}
proof p(a:u8){get_byte([a])==a}";
    let resolved = Parsed::new(source).unwrap().resolve().unwrap();
    let links: Vec<_> = resolved.links().values().copied().collect();
    assert_eq!(
        links,
        [
            Binding::Parameter(0, 0),
            Binding::Global(0),
            Binding::Local((2, 31)),
            Binding::Get,
            Binding::Parameter(1, 0),
            Binding::Global(1),
            Binding::Parameter(2, 0),
            Binding::Parameter(2, 0),
        ]
    );
    let program = resolved.annotate().unwrap().verify().unwrap();
    assert_eq!(program.reports.len(), 1);
    assert!(emit(&program, Mode::Freestanding).is_ok());
}

#[test]
fn rejection_is_phase_specific() {
    assert!(Parsed::new("fn f(").is_err());
    for invalid in [
        "fn f()->u8{g()} fn g()->u8{1u8}",
        "fn f()->u8{let x=x; x}",
        "fn f(y:u8)->u8{let y=1u8; y}",
        "proof p(){true} proof q(){p()}",
        "fn f()->u8{if true {let x=1u8; x} else {x}}",
    ] {
        assert!(
            Parsed::new(invalid).unwrap().resolve().is_err(),
            "{invalid}"
        );
    }
    for invalid in [
        "fn f()->u8{1u32}",
        "fn f()->u8{get([1u8],true)}",
        "proof p(){true || print(\"no\")}",
    ] {
        assert!(Parsed::new(invalid)
            .unwrap()
            .resolve()
            .unwrap()
            .annotate()
            .is_err());
    }
    let typed = Parsed::new("proof p(){false}")
        .unwrap()
        .resolve()
        .unwrap()
        .annotate()
        .unwrap();
    assert!(typed.verify().unwrap_err().contains("counterexample"));
}

#[test]
fn check_real_examples() {
    for source in [
        include_str!("../../examples/arithmetic.vy"),
        include_str!("../../examples/buffer.vy"),
        include_str!("../../examples/greeting.vy"),
    ] {
        Parsed::new(source)
            .unwrap()
            .resolve()
            .unwrap()
            .annotate()
            .unwrap()
            .verify()
            .unwrap();
    }
}
