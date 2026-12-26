use veyra::{parse, verify};
fn vals(i: u8) -> [bool; 4] {
    [8, 4, 2, 1].map(|b| i & b != 0)
}
fn matches(i: u8) -> String {
    let [a, b, c, d] = vals(i);
    format!("a=={a} && b=={b} && c=={c} && d=={d}")
}
fn main() {
    for bad in 0..16 {
        for trap in 0..16 {
            let src=format!("proof prior(a:bool){{a==a}} proof next(a:bool,b:bool,c:bool,d:bool){{if {}{{1/0==0}}else{{!({})}}}}",matches(trap),matches(bad));
            let e = verify(&parse(&src).unwrap(), 64).unwrap_err();
            let [a, b, c, d] = vals(bad.min(trap));
            let bind = format!("{{a={a}, b={b}, c={c}, d={d}}}");
            let expected = if trap <= bad {
                format!("proof 'next' failed at {bind}: division by zero")
            } else {
                format!("proof 'next' false; counterexample {bind}")
            };
            assert_eq!(e.message, expected);
        }
    }
}
