//! Interpret concrete derivations before comparing with veyra::parse.
#[path = "table.rs"]
mod table;
use std::collections::BTreeSet;
use table::{Node, Table};
use veyra::Type;

#[derive(Debug, PartialEq)]
struct Decl {
    proof: bool,
    name: String,
    params: Vec<(String, Type)>,
    result: Type,
    body: String,
}

fn ty(t: &Node, d: usize) -> Option<Type> {
    if d > 256 {
        return None;
    }
    let c = &t.children;
    Some(match c[0].text {
        "bool" => Type::Bool,
        "u8" => Type::U8,
        "u32" => Type::U32,
        "[" => Type::Buffer(c[3].text.parse().ok().filter(|n| (1..=256).contains(n))?),
        "fn" => {
            let mut args = vec![];
            if c[2].name == "types" {
                for p in c[2].children.iter().step_by(2) {
                    args.push(ty(p, d + 1)?);
                }
            }
            Type::Fn(args, Box::new(ty(c.last()?, d + 1)?))
        }
        _ => panic!("missing type action"),
    })
}

fn definition(t: &Node) -> Option<Decl> {
    let c = &t.children;
    let proof = c[0].text == "proof";
    let mut params = vec![];
    if c[3].name == "params" {
        for p in c[3].children.iter().step_by(2) {
            params.push((p.children[0].text.to_owned(), ty(&p.children[2], 0)?));
        }
    }
    let ret = &c[c.len() - 2];
    let result = if proof {
        Type::Bool
    } else if ret.text == "unit" {
        Type::Unit
    } else {
        ty(ret, 0)?
    };
    Some(Decl {
        proof,
        name: c[1].text.to_owned(),
        params,
        result,
        body: block(c.last()?, 0)?,
    })
}

fn block(t: &Node, d: usize) -> Option<String> {
    let c = &t.children;
    let bindings = &c[1..c.len() - 2];
    if d > 256 || bindings.len() > 256 {
        return None;
    }
    let mut value = expr(&c[c.len() - 2], d + 1)?;
    for binding in bindings.iter().rev() {
        let b = &binding.children;
        value = format!("let({},{},{value})", b[1].text, expr(&b[3], d + 1)?);
    }
    Some(value)
}

fn args(t: &Node, d: usize) -> Option<String> {
    Some(
        t.children
            .iter()
            .step_by(2)
            .map(|x| expr(x, d))
            .collect::<Option<Vec<_>>>()?
            .join(","),
    )
}

fn expr(t: &Node, d: usize) -> Option<String> {
    fold(t, d, &mut 0)
}

// Grammar levels share the counter along the left spine. Each right
// operand, group, argument or negated prefix gets a fresh budget.
fn fold(t: &Node, d: usize, ops: &mut usize) -> Option<String> {
    if d > 256 {
        return None;
    }
    let c = &t.children;
    match t.name {
        "expr" | "andExpr" | "equality" | "order" | "sum" | "product" => {
            let mut left = fold(&c[0], d, ops)?;
            for pair in c[1..].chunks_exact(2) {
                *ops += 1;
                if *ops > 256 {
                    return None;
                }
                left = format!("({left}{}{})", pair[0].text, expr(&pair[1], d + 1)?);
            }
            Some(left)
        }
        "prefix" if c[0].text == "!" => Some(format!("!({})", expr(&c[1], d + 1)?)),
        "prefix" => fold(&c[0], d, ops),
        "postfix" => {
            let mut value = fold(&c[0], d, ops)?;
            let mut i = 1;
            while i < c.len() {
                *ops += 1;
                if *ops > 256 {
                    return None;
                }
                i += 1;
                let actual = if c[i].name == "args" {
                    i += 1;
                    args(&c[i - 1], d + 1)?
                } else {
                    String::new()
                };
                value = format!("{value}({actual})");
                i += 1;
            }
            Some(value)
        }
        "primary" => match c[0].text {
            "if" => Some(format!(
                "if({},{},{})",
                expr(&c[1], d + 1)?,
                block(&c[2], d + 1)?,
                block(&c[4], d + 1)?
            )),
            "(" => expr(&c[1], d + 1),
            "[" => Some(format!("[{}]", args(&c[1], d + 1)?)),
            "print" => Some(format!("print({:?})", string(c[2].text)?)),
            "true" => Some("1:bool".into()),
            "false" => Some("0:bool".into()),
            _ if c[0].name == "integer" => {
                let n = c[0].children[0].text;
                Some(if let Some(v) = n.strip_suffix("u8") {
                    format!("{}:u8", v.parse::<u8>().ok()?)
                } else {
                    format!(
                        "{}:u32",
                        n.strip_suffix("u32").unwrap_or(n).parse::<u32>().ok()?
                    )
                })
            }
            name if name == "get" || c[0].name == "id" => Some(name.to_owned()),
            other => panic!("missing primary action for {other}"),
        },
        _ => panic!("missing action for {}", t.name),
    }
}

// Decode the complete UTF-16 stream independently of the scanner's
// surrogate arithmetic. Test inputs use whole, space-free lexemes.
fn string(s: &str) -> Option<String> {
    let mut chars = s.strip_prefix('"')?.strip_suffix('"')?.chars();
    let mut units = Vec::new();
    while let Some(ch) = chars.next() {
        let scalar = match ch {
            '\u{0}'..='\u{1f}' | '"' => return None,
            '\\' => match chars.next()? {
                'u' => {
                    let mut unit = 0u16;
                    for _ in 0..4 {
                        unit = unit * 16 + chars.next()?.to_digit(16)? as u16;
                    }
                    units.push(unit);
                    continue;
                }
                'b' => '\x08',
                'f' => '\x0c',
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                esc @ ('"' | '/' | '\\') => esc,
                _ => return None,
            },
            _ => ch,
        };
        units.extend_from_slice(scalar.encode_utf16(&mut [0; 2]));
    }
    String::from_utf16(&units).ok()
}

fn compare(table: &Table, words: &[&str], used: &mut BTreeSet<usize>) -> bool {
    let kinds: Vec<_> = words
        .iter()
        .map(|w| {
            let exact = format!("'{w}'");
            if table.terminals.contains(&exact) {
                exact
            } else if w.starts_with('"') {
                "string".to_owned()
            } else if w.as_bytes()[0].is_ascii_digit() {
                if w.bytes().all(|b| b.is_ascii_digit()) {
                    "decimal"
                } else {
                    let digits = w
                        .strip_suffix("u8")
                        .or_else(|| w.strip_suffix("u32"))
                        .unwrap();
                    assert!(digits.bytes().all(|b| b.is_ascii_digit()));
                    "suffixed"
                }
                .to_owned()
            } else {
                assert!(w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
                "id".to_owned()
            }
        })
        .collect();
    let mut tokens: Vec<_> = kinds
        .iter()
        .zip(words)
        .map(|(k, &w)| (k.as_str(), w))
        .collect();
    tokens.push(("EOF", ""));
    let expected = table.parse(&tokens, used).and_then(|tree| {
        tree.children
            .iter()
            .filter(|x| x.name == "definition")
            .map(definition)
            .collect::<Option<Vec<_>>>()
    });
    let source = words.join(" ");
    let actual = veyra::parse(&source).ok().map(|defs| {
        defs.iter()
            .map(|d| Decl {
                proof: d.proof,
                name: d.name.clone(),
                params: d.params.clone(),
                result: d.result.clone(),
                body: super::shape(&d.body),
            })
            .collect::<Vec<_>>()
    });
    assert_eq!(actual, expected, "{source}");
    actual.is_some()
}

#[test]
fn grammar_table_and_single_token_edits() {
    let table = Table::build();
    let mut alphabet: Vec<_> = table
        .terminals
        .iter()
        .filter_map(|s| s.strip_prefix('\'')?.strip_suffix('\''))
        .collect();
    alphabet.extend([
        "x",
        "0",
        "257",
        "1u8",
        "256u8",
        "12u32",
        "4294967296",
        r#""π""#,
        r#""\q""#,
    ]);
    let mut used = BTreeSet::new();
    let seeds = [
        "",
        "proof p ( ) { true } fn main ( ) -> unit { print ( \"λ\\uD83D\\uDE00\" ) }",
        "fn f ( a : fn ( u8 , bool ) -> u32 , b : [ u8 ; 002 ] ) -> fn ( ) -> bool { \
         let x = [ 0u8 , 1u8 ] ; let y = get ( x , 0 ) ; \
         if ! false { a ( y , true ) ( ) } else { ( b ) } }",
        "proof q ( x : u32 ) { x * 2 / 1 % 3 + 4 - 5 < 6 <= 7 > 8 >= 9 == x != 0 && true || false }",
    ];
    for source in seeds {
        let words: Vec<_> = source.split_whitespace().collect();
        assert!(compare(&table, &words, &mut used));
    }
    assert_eq!(used.len(), table.production_count());
    let mut checked = 0;
    for source in seeds {
        let words: Vec<_> = source.split_whitespace().collect();
        for i in 0..=words.len() {
            let mut edit = words.clone();
            if i < words.len() {
                edit.remove(i);
                compare(&table, &edit, &mut BTreeSet::new());
                checked += 1;
            }
            for &word in &alphabet {
                let mut edit = words.clone();
                edit.insert(i, word);
                compare(&table, &edit, &mut BTreeSet::new());
                checked += 1;
                if i < words.len() && words[i] != word {
                    edit.remove(i + 1);
                    compare(&table, &edit, &mut BTreeSet::new());
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 11_772);
}

#[test]
fn interacting_guards() {
    // The unguarded reference grammar builds all layers before applying
    // the side conditions. Give it enough stack for nested derivations.
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let table = Table::build();
            let check = |program: String, valid: bool| {
                let words: Vec<_> = program.split_whitespace().collect();
                assert_eq!(
                    compare(&table, &words, &mut BTreeSet::new()),
                    valid,
                    "{program}"
                );
            };
            for n in [254, 255, 256, 257] {
                let calls = " ( )".repeat(n);
                let bindings = "let x = 0 ; ".repeat(n);
                let nested = "! ".repeat(n - 1);
                check(format!("proof p ( ) {{ {bindings}x{calls} }}"), n <= 256);
                check(format!("proof p ( ) {{ x{calls} + y }}"), n < 256);
                check(format!("proof p ( ) {{ ( x{calls} ) + y }}"), n <= 256);
                check(format!("proof p ( ) {{ x + y{calls} }}"), n <= 256);
                check(format!("proof p ( ) {{ {nested}f ( ) }}"), n <= 256);
                check(format!("proof p ( ) {{ {nested}f ( x ) }}"), n < 256);
                check(
                    format!("proof p ( ) {{ {nested}if x {{ y }} else {{ z }} }}"),
                    n < 255,
                );
                let types = "fn ( ) -> ".repeat(n);
                check(
                    format!("fn f ( x : {types}u8 ) -> {types}u32 {{ x }}"),
                    n <= 256,
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
