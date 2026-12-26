use veyra::Program;
const LIB: &str = include_str!("../library/verification/pairs.vy");

#[test]
fn order_proof_checks_the_product_and_duplicate_diagonal() {
    let checked = Program::load(LIB).unwrap();
    assert_eq!(checked.reports.len(), 2);
    assert!(
        checked.reports[0].contains("order_pair_correct: exhaustive finite proof, 65536 cases;")
    );
    assert!(
        checked.reports[1].contains("duplicates_preserved: exhaustive finite proof, 256 cases;")
    );
}

#[test]
fn ordering_and_permutation_are_separate_obligations() {
    let body = "if x <= y { [x, y] } else { [y, x] }";
    for (defect, first_failure) in [("[x, y]", "x=1, y=0"), ("[x, x]", "x=0, y=1")] {
        let modified = LIB.replace(body, defect);
        assert_ne!(LIB, modified);
        let error = Program::load(&modified).unwrap_err().to_string();
        assert!(
            error.contains("proof 'order_pair_correct' false"),
            "{error}"
        );
        assert!(error.contains(first_failure), "{error}");
    }
}
