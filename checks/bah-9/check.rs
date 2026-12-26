use veyra::{parse, verify, Program};

#[test]
fn first_false_matches_the_independent_product_rank() {
    for first_byte in [false, true] {
        let binders = if first_byte {
            "x:u8,b:bool"
        } else {
            "b:bool,x:u8"
        };
        let source = |condition: &str| {
            format!(
                "fn keep(x:u8)->u8{{x}}
             proof earlier(){{true}}
             proof property({binders}){{{condition}}}
             proof after(){{true}}"
            )
        };
        let all = source("keep(x)==x && (b || !b)");
        let program = Program::load(&all).unwrap();
        assert_eq!(program.reports.len(), 3);
        assert!(program.reports[0].contains("earlier: exhaustive finite proof, 1 cases"));
        assert!(program.reports[1].contains("property: exhaustive finite proof, 512 cases"));
        assert!(program.reports[2].contains("after: exhaustive finite proof, 1 cases"));
        for rank in 0..512 {
            let (x, b) = if first_byte {
                (rank / 2, rank % 2 != 0)
            } else {
                (rank % 256, rank >= 256)
            };
            let target = format!("keep(x)!={x}u8 || b!={b}");
            let bindings = if first_byte {
                format!("x={x}, b={b}")
            } else {
                format!("b={b}, x={x}")
            };
            // Every tuple except the selected one must pass.
            let wrong = source(&target).replace("after(){true}", "after(){false}");
            let failure = Program::load(&wrong).unwrap_err();
            assert_eq!(
                failure.message,
                format!("proof 'property' false; counterexample {{{bindings}}}")
            );
            // A short-circuited trap is forced exactly at the selected tuple.
            let forced = source(&format!("({target}) || 1u8/0u8==0u8"));
            let defs = parse(&forced).unwrap();
            let trap = verify(&defs, 100).unwrap_err();
            assert_eq!(
                trap.message,
                format!("proof 'property' failed at {{{bindings}}}: division by zero")
            );
            assert_eq!(trap.token.text, "/");
        }
    }
}
