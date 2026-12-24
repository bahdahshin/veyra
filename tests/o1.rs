//! Bounded refinement checks at the parse boundary, before type inference.
use std::collections::BTreeMap;
use veyra::{parse, Expr, Kind, Type};

fn shape(e: &Expr) -> String {
    assert!(e.ty.is_none());
    let list = |xs: &[Expr]| xs.iter().map(shape).collect::<Vec<_>>().join(",");
    match &e.kind {
        Kind::Name(s) => s.clone(),
        Kind::Not(x) => format!("!({})", shape(x)),
        Kind::Binary(op, l, r) => format!("({}{}{})", shape(l), op, shape(r)),
        Kind::Call(f, args) => format!("{}({})", shape(f), list(args)),
        Kind::Buffer(xs) => format!("[{}]", list(xs)),
        Kind::Let(x, v, b) => format!("let({x},{},{})", shape(v), shape(b)),
        Kind::If(c, y, n) => format!("if({},{},{})", shape(c), shape(y), shape(n)),
        Kind::Literal(v, t) => format!("{v}:{t}"),
        Kind::Print(s) => format!("print({s:?})"),
    }
}

// Bottom-up grammar by exact token count. Each nonterminal stores its
// spelling and fully grouped meaning. No precedence climbing or lexer calls.
type Language = BTreeMap<String, String>;

fn extend(table: &mut [Language], op: &str, rhs: &[Language], n: usize) {
    table[n] = rhs[n].clone();
    let (smaller, current) = table.split_at_mut(n);
    for i in 1..n {
        product(&smaller[i], op, &rhs[n - i - 1], &mut current[0]);
    }
}

fn product(left: &Language, op: &str, right: &Language, out: &mut Language) {
    for (l, a) in left {
        for (r, b) in right {
            let tree = match op {
                "," => format!("{a},{b}"),
                "(" => format!("{a}({b})"),
                _ => format!("({a}{op}{b})"),
            };
            let end = if op == "(" { ")" } else { "" };
            assert!(out.insert(format!("{l}{op}{r}{end}"), tree).is_none());
        }
    }
}

#[test]
fn bounded_recursive_grammar() {
    const N: usize = 5;
    let mut sum = vec![Language::new(); N + 1];
    let mut mul = sum.clone();
    let mut prefix = sum.clone();
    let mut post = sum.clone();
    let mut args = sum.clone();
    args[0].insert(String::new(), String::new()); // optional call arguments only
    post[1].insert("x".into(), "x".into());
    for n in 1..=N {
        if n >= 3 {
            for (s, t) in &sum[n - 2] {
                post[n].insert(format!("({s})"), t.clone());
            }
            for (s, t) in &args[n - 2] {
                post[n].insert(format!("[{s}]"), format!("[{t}]"));
            }
            let (smaller, current) = post.split_at_mut(n);
            for i in 1..=n - 2 {
                product(&smaller[i], "(", &args[n - i - 2], &mut current[0]);
            }
        }
        prefix[n] = post[n].clone();
        let (smaller, current) = prefix.split_at_mut(n);
        for (s, t) in &smaller[n - 1] {
            current[0].insert(format!("!{s}"), format!("!({t})"));
        }
        extend(&mut mul, "*", &prefix, n);
        extend(&mut sum, "+", &mul, n);
        extend(&mut args, ",", &sum, n);
    }

    let alphabet = b"x!()+*[],";
    let mut checked = 0;
    for (n, valid) in sum.iter().enumerate() {
        for mut index in 0..alphabet.len().pow(n as u32) {
            let mut s = String::new();
            for _ in 0..n {
                s.push(alphabet[index % alphabet.len()] as char);
                index /= alphabet.len();
            }
            // Spaces ensure x x never fuses into a longer identifier.
            let spaced = s.chars().map(|c| format!("{c} ")).collect::<String>();
            let actual = parse(&format!("proof p(){{{spaced}}}")).ok()
                .map(|defs| shape(&defs[0].body));
            assert_eq!(actual.as_ref(), valid.get(&s), "{spaced}");
            checked += 1;
        }
    }
    assert_eq!(checked, 66_430);
}

// The rightmost weakest operator is the root of a left-folded chain.
fn split_tree(ops: &[(&str, usize)], start: usize) -> String {
    let Some((i, (op, _))) = ops.iter().enumerate().rev().min_by_key(|(_, p)| p.1) else {
        return format!("x{start}");
    };
    format!("({}{op}{})", split_tree(&ops[..i], start), split_tree(&ops[i + 1..], start + i + 1))
}

#[test]
fn all_binary_triples() {
    let levels = ["||", "&&", "== !=", "< <= > >=", "+ -", "* / %"];
    let ops: Vec<_> = levels.iter().enumerate()
        .flat_map(|(i, level)| level.split_whitespace().map(move |op| (op, i))).collect();
    for &a in &ops {
        for &b in &ops {
            for &c in &ops {
                let s = format!("proof p(){{x0{}x1{}x2{}x3}}", a.0, b.0, c.0);
                assert_eq!(shape(&parse(&s).unwrap()[0].body), split_tree(&[a,b,c], 0), "{s}");
            }
        }
    }
}

#[test]
fn declaration_folds_and_truncation() {
    let source = "fn f(g:fn([u8;2])->bool)->u32{let a=[1u8,2u8];let b=g(a);if b{0}else{1}}";
    let defs = parse(source).unwrap();
    assert_eq!(defs.len(), 1);
    let d = &defs[0];
    assert!(!d.proof);
    assert_eq!(d.name, "f");
    assert_eq!(d.params, vec![("g".into(), Type::Fn(vec![Type::Buffer(2)], Box::new(Type::Bool)))]);
    assert_eq!(d.result, Type::U32);
    assert_eq!(shape(&d.body), "let(a,[1:u8,2:u8],let(b,g(a),if(b,0:u32,1:u32)))");
    for i in 1..source.len() {
        assert!(parse(&source[..i]).is_err(), "prefix length {i}");
    }
    assert!(parse(&format!("{source} fn")).is_err());
}

#[test]
fn decimal_domains() {
    for n in 0..=u16::MAX {
        let lit = parse(&format!("proof p(){{{n}u8}}"));
        if n <= 255 {
            assert!(matches!(lit.unwrap()[0].body.kind, Kind::Literal(v, Type::U8) if v == n as u64));
        } else {
            assert!(lit.unwrap_err().message.contains("literal out of range"));
        }
        let ty = parse(&format!("fn f()->[u8;{n}]{{0}}"));
        if (1..=256).contains(&n) {
            assert_eq!(ty.unwrap()[0].result, Type::Buffer(n as usize));
        } else {
            assert!(ty.unwrap_err().message.contains("buffer length"));
        }
    }
    for suffix in ["", "u32"] {
        let zeros = "0".repeat(100);
        let ok = parse(&format!("proof p(){{{zeros}4294967295{suffix}}}")).unwrap();
        assert!(matches!(ok[0].body.kind, Kind::Literal(4294967295, Type::U32)));
        for n in ["4294967296", "18446744073709551616"] {
            assert!(parse(&format!("proof p(){{{n}{suffix}}}")).is_err());
        }
    }
}

#[test]
fn type_and_group_depth() {
    std::thread::Builder::new().stack_size(32 * 1024 * 1024).spawn(|| {
        for n in [256, 257] {
            let ty = format!("{}u8", "fn()->".repeat(n));
            let expr = format!("{}x{}", "(".repeat(n - 1), ")".repeat(n - 1));
            for source in [format!("fn f()->{ty}{{0}}"), format!("proof p(){{{expr}}}")] {
                let result = parse(&source);
                if n == 256 {
                    result.unwrap();
                } else {
                    assert_eq!(result.unwrap_err().message, "source nesting limit exceeded");
                }
            }
        }
    }).unwrap().join().unwrap();
}

#[test]
fn malformed_utf8_in_a_comment_never_reaches_parse() {
    // A lossy decoder would silently accept these programs as empty.
    let path = std::env::temp_dir().join(format!("veyra-o1-{}.vy", std::process::id()));
    let mut file = std::fs::File::create_new(&path).unwrap();
    for bytes in [&[0x80][..], &[0xc0, 0xaf], &[0xed, 0xa0, 0x80], &[0xf0, 0x90]] {
        use std::io::{Seek, Write};
        file.rewind().unwrap();
        file.set_len(0).unwrap();
        file.write_all(b"//").unwrap();
        file.write_all(bytes).unwrap();
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_veyra"))
            .arg("check").arg(&path).output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stderr).contains("UTF-8"));
    }
    std::fs::remove_file(path).unwrap();
}

#[path = "o1/grammar.rs"]
mod grammar;
