//! Exhaust all products accepted by the production certificate decoder.
use std::path::Path;
use veyra::{Program, Type, Value, Values};
mod evidence;
fn main() {
    let mut pending = vec![(vec![], 0usize)];
    let mut totals = (0, 0, 0);
    while let Some((args, bits)) = pending.pop() {
        let src = format!("proof law({}){{true}}", args.join(","));
        let defs = veyra::parse(&src).unwrap();
        let d = &defs[0];
        if bits > 16 {
            assert!(evidence::domain_size(d).is_err());
            assert!(veyra::typecheck(&mut defs.clone()).is_err());
            totals.2 += 1;
            continue;
        }
        let len = 1u64 << bits;
        assert_eq!(evidence::domain_size(d), Ok(len));
        let mut env = Values::new();
        for rank in 0..len {
            evidence::assignment(d, rank, &mut env).unwrap();
            assert_eq!(env.len(), args.len());
            // Left inverse over a finite codomain of equal cardinality.
            let mut recovered = 0;
            for (name, t) in &d.params {
                let Value::Scalar(n) = env[name] else {
                    panic!()
                };
                let width = match t {
                    Type::Bool => 1,
                    Type::U8 => 8,
                    _ => panic!(),
                };
                assert!(n < 1 << width);
                recovered = (recovered << width) | n;
            }
            assert_eq!(rank, recovered);
        }
        totals.0 += 1;
        totals.1 += len;
        for (ty, b) in [("bool", 1), ("u8", 8)] {
            let mut next = args.clone();
            next.push(format!("z{}:{ty}", 16 - args.len()));
            pending.push((next, bits + b));
        }
    }
    assert_eq!(totals, (63, 1245439, 64));
    println!("signatures, ranks and oversized frontier = {totals:?}");
    // Check every individual omission and excess cost, including the last tuple.
    let s = "fn f(x:u8)->u8{x+1u8} proof p(x:u8){x==255u8 || f(x)>x}";
    let mut cert = vec![];
    evidence::certify(s, &Program::load(s).unwrap(), &mut cert).unwrap();
    let replay = |bytes: &[u8]| evidence::replay(Path::new("p"), s, bytes);
    assert_eq!(replay(&cert), Ok(256));
    for slot in 0..256 {
        let offset = cert.len() - 8 * (256 - slot);
        let mut corrupt = cert.clone();
        corrupt[offset] += 1;
        assert!(replay(&corrupt)
            .unwrap_err()
            .contains(&format!("case {slot}:")));
        assert!(replay(&cert[..offset]).is_err());
    }
    assert!(evidence::replay(Path::new("p"), &s.replace("+1", "+0"), cert.as_slice()).is_err());
    cert.push(0);
    assert!(replay(&cert).is_err());
}
