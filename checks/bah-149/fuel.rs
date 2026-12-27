fn main() {
    let src = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let p = veyra::Program::load(&src).unwrap();
    let err = veyra::verify(&p.defs, 0).unwrap_err();
    assert!(err.message.contains("budget exhausted"));
    assert_eq!(veyra::verify(&p.defs, veyra::MAX_STEPS).unwrap(), p.reports);
}
