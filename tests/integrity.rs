//! Exercise only the public interface, as an external Rust client.
use veyra::{
    backend::{emit, Mode},
    parse, typecheck, verify, Kind, Program, Type, MAX_STEPS,
};

#[test]
fn revalidate_maximum_chain_on_worker_stack() {
    let source = format!("fn main()->u32{{0{}}} proof ok(){{true}}", "+1".repeat(256));
    let p = Program::load(&source).unwrap();
    std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || assert_eq!(verify(&p.defs, MAX_STEPS).unwrap(), p.reports))
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn raw_verification_enforces_the_whole_typecheck() {
    for (source, expected) in [
        ("proof p(x:u32){true}", "complete bool and u8"),
        ("proof p(a:u8,b:u8,c:bool){true}", "exceeds 65536"),
        ("proof p(){1}", "expected bool"),
        ("proof p(){true || print(\"hidden\")}", "forbidden"),
        ("proof p(){get()==0u8}", "get expects"),
        ("proof p(){true} fn f()->u8{1}", "expected u8"),
        ("proof p(){missing()}", "unknown name"),
    ] {
        let defs = parse(source).unwrap();
        let error = verify(&defs, MAX_STEPS).unwrap_err();
        assert!(error.message.contains(expected), "{source}: {error}");
    }
}

#[test]
fn standalone_verification_recomputes_widths_and_respects_budgets() {
    let mut defs = parse("proof p(x:u8){x+1u8-1u8==x && 255u8+1u8==0u8}").unwrap();
    let reports = verify(&defs, MAX_STEPS).unwrap();
    assert!(reports[0].contains("256 cases"));
    assert!(defs[0].body.ty.is_none());
    typecheck(&mut defs).unwrap();
    assert_eq!(defs[0].body.ty, Some(Type::Bool));
    assert_eq!(verify(&defs, MAX_STEPS).unwrap(), reports);
    assert!(verify(&defs, 1)
        .unwrap_err()
        .message
        .contains("budget exhausted"));
}

#[test]
fn detached_definitions_cannot_change_a_checked_snapshot() {
    let p = Program::load("fn main()->u32{1} proof p(){main()==1}").unwrap();
    let mut detached = p.defs.clone();
    let mut reports = p.reports.clone();
    reports.clear();
    detached[0] = Program::load("fn main()->u32{2}").unwrap().defs[0].clone();
    assert!(verify(&detached, MAX_STEPS)
        .unwrap_err()
        .message
        .contains("counterexample"));
    detached.reverse();
    assert!(verify(&detached, MAX_STEPS)
        .unwrap_err()
        .message
        .contains("unknown name"));

    assert_eq!(p.reports, verify(&p.defs, MAX_STEPS).unwrap());
    assert_eq!(p.reports.len(), 1);
    assert!(matches!(
        p.entry().unwrap().body.kind,
        Kind::Literal(1, Type::U32)
    ));
    assert_eq!(p.reference_output().unwrap(), b"1\n");
    for mode in [Mode::Hosted, Mode::Freestanding] {
        let code = emit(&p, mode).unwrap();
        assert!(code.contains("vy_fn_main"));
        assert!(!code.contains("vy_fn_p"));
    }
}

#[test]
fn annotations_from_a_different_signature_are_untrusted() {
    let p = Program::load("fn f()->bool{true} proof ok(){f()}").unwrap();
    let mut mixed = p.defs.clone();
    mixed[0] = Program::load("fn f()->u32{1}").unwrap().defs[0].clone();
    let error = verify(&mixed, MAX_STEPS).unwrap_err();
    assert!(error.message.contains("expected bool"), "{error}");
}
