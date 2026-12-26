use veyra::{parse, typecheck};
fn check(s: &str) -> bool {
    typecheck(&mut parse(s).unwrap()).is_ok()
}
fn main() {
    let decl = [
        "fn root(x:u8)->u8{x}",
        "fn left(x:u8)->u8{root(x)}",
        "fn right(x:u8)->u8{root(x)}",
        "fn combine(b:bool)->u8{if b{let y=left(1u8);y}else{let y=right(2u8);y}}",
    ];
    let mut count = 0;
    for i in 0..256 {
        let p = [i % 4, i / 4 % 4, i / 16 % 4, i / 64];
        if !(0..4).all(|j| p.contains(&j)) {
            continue;
        }
        count += 1;
        let src = p.map(|j| decl[j]).join("\n");
        assert_eq!(check(&src), p[0] == 0 && p[3] == 3, "{src}");
    }
    assert_eq!(count, 24);
    for body in [
        "if true{let y=x;y}else{y}",
        "if true{x}else{let x=0u8;x}",
        "if true{x}else{let y=0;y}",
        "if true{x}else{let y=y;y}",
        "if true{x}else{let y=0u8;let y=x;y}",
    ] {
        assert!(!check(&format!("fn f(x:u8)->u8{{{body}}}")));
    }
}
