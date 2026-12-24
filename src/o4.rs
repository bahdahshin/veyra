//! Check the real verifier at the point where it hands off each tuple.
//! The oracle unpacks the ordinal as a bit string, without nested loops.
use super::{parse, verify, Definition, Type, Values, MAX_CASES};
use std::cell::RefCell;

struct Trace {
    // Parameter order need not agree with the map's key order.
    fields: Vec<(String, u32)>,
    next: u64,
}

thread_local! {
    static TRACE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

pub(super) fn observe(env: &Values, steps: u64) {
    TRACE.with_borrow_mut(|slot| {
        let Some(trace) = slot else { return };
        assert_eq!(steps, 0, "budget carried over at tuple {}", trace.next);
        assert_eq!(env.len(), trace.fields.len());
        let mut ordinal = trace.next;
        for (name, width) in trace.fields.iter().rev() {
            let expected = ordinal & ((1 << width) - 1);
            assert_eq!(env[name].number(), expected, "tuple {}, {name}", trace.next);
            ordinal >>= width;
        }
        assert_eq!(ordinal, 0, "extra tuple");
        trace.next += 1;
    });
}

fn run(d: &Definition, limit: u64, visits: u64) -> super::Result<Vec<String>> {
    let fields = d
        .params
        .iter()
        .map(|(name, ty)| {
            (
                name.clone(),
                match ty {
                    Type::Bool => 1,
                    Type::U8 => 8,
                    _ => panic!("unsupported binder in oracle"),
                },
            )
        })
        .collect();
    TRACE.set(Some(Trace { fields, next: 0 }));
    let result = verify(std::slice::from_ref(d), limit);
    let trace = TRACE.take().unwrap();
    assert_eq!(trace.next, visits, "signature {:?}", d.params);
    result
}

#[test]
fn complete_tuple_enumeration() {
    assert_eq!(MAX_CASES, 1 << 16);
    let mut d = parse("proof p() { true }").unwrap().remove(0);
    let mut signatures = 0;
    let mut leaves = 0;
    let mut rejected = 0;

    // Enumerate ordered compositions of 0..=16 bits, including the empty
    // product. Stop each branch at its first oversized extension.
    let mut pending = vec![(Vec::new(), 0)];
    while let Some((params, bits)) = pending.pop() {
        d.0.params = params;
        if bits > 16 {
            let err = run(&d, 1, 0).unwrap_err();
            assert!(err.message.contains("exceeds 65536 cases"));
            rejected += 1;
            continue;
        }
        let count = 1u64 << bits;
        let reports = run(&d, 1, count).unwrap();
        assert_eq!(
            reports,
            [format!(
                "verified p: exhaustive finite proof, {count} cases; no user axioms"
            )]
        );
        signatures += 1;
        leaves += count;
        for (ty, width) in [(Type::Bool, 1), (Type::U8, 8)] {
            let mut next = d.params.clone();
            next.push((format!("x{}", 16 - next.len()), ty));
            pending.push((next, bits + width));
        }
    }
    assert_eq!((signatures, leaves, rejected), (63, 1_245_439, 64));
}

#[test]
fn enumeration_stops_on_first_failure() {
    // Failure immediately after the carry from (false, 255) to (true, 0).
    for (body, limit, reason) in [
        ("!flag", 10, "counterexample"),
        ("!flag || 1u8 / x == 1u8", 10, "division by zero"),
        ("!flag || true", 3, "budget exhausted"),
    ] {
        let source = format!("proof p(flag: bool, x: u8) {{ {body} }}");
        let d = parse(&source).unwrap().remove(0);
        let e = run(&d, limit, 257).unwrap_err();
        assert!(e.message.contains(reason), "{}", e.message);
        assert!(e.message.contains("flag=true, x=0"), "{}", e.message);
    }
}
