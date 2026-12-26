//! Conformance examples for docs/grammar.md. Keep parse and type failures distinct.
use veyra::{parse, typecheck, Definition, Program, Type};

fn checked(source: &str) -> Vec<Definition> {
    let mut defs = parse(source).unwrap_or_else(|e| panic!("{source}\n{e}"));
    typecheck(&mut defs).unwrap_or_else(|e| panic!("{source}\n{e}"));
    defs
}

fn type_error(source: &str, expected: &str) {
    let mut defs = parse(source).unwrap_or_else(|e| panic!("{source}\n{e}"));
    let error = typecheck(&mut defs).unwrap_err();
    assert!(error.message.contains(expected), "{source}\n{error}");
}

#[test]
fn words_and_token_boundaries() {
    assert!(checked("// ignored\rstill a comment\n").is_empty());
    checked("fn\t_(_1:u8)->u8{\x0clet True=_1;// π\r\nTrue}");
    for word in [
        "fn", "proof", "let", "if", "else", "true", "false", "get", "print", "bool", "u8", "u32",
        "unit",
    ] {
        let source = format!("fn {word}()->u32{{0}}");
        assert!(parse(&source).is_err(), "{source}");
        checked(&format!("fn {word}2()->u32{{0}}"));
    }
    for bad in ["fn π()->u32{0}", "fn 1a()->u32{0}", "fn\x0bf()->u32{0}"] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    // The integer consumes its suffix without requiring a word boundary.
    for (body, next) in [("1u8x", "x"), ("1u32x", "x"), ("1 u8", "u8")] {
        let error = parse(&format!("fn f()->u8{{{body}}}")).unwrap_err();
        assert_eq!(error.token.text, next);
    }
}

#[test]
fn quoted_text_and_unicode_escapes() {
    let p = Program::load(r#"fn main()->unit{(print("λ//\"\\\/\b\f\n\r\t\u0000\uD83D\uDE00"))}"#)
        .unwrap();
    assert_eq!(
        p.reference_output().unwrap(),
        "λ//\"\\/\x08\x0c\n\r\t\0😀".as_bytes()
    );
    for text in ["\t", "\n", r"\u12", r"\uDC00", r"\uD800\u0041", r"\x41"] {
        let source = format!(r#"fn main()->unit{{print("{text}")}}"#);
        assert!(parse(&source).is_err(), "{source}");
    }
}

#[test]
fn list_and_block_syntax() {
    for source in [
        "fn f(a:u8,)->u8{a}",
        "fn f(a:fn(u8,)->u8)->u8{a(1u8)}",
        "fn f()->u8{get([1u8],0,)}",
        "fn f()->[u8;1]{[1u8,]}",
        "fn f()->[u8;1]{[]}",
        "fn f()->[u8;1u8]{[1u8]}",
        "fn f()->u32{let x=1;}",
        "proof p()->bool{true}",
        "fn f(a:fn()->unit)->u32{0}",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn buffer_length_checks_distinguish_syntax_from_inference() {
    for n in [0, 257] {
        assert!(parse(&format!("fn f(x:[u8;{n}])->u8{{get(x,0)}}")).is_err());
    }
    let items = vec!["0u8"; 256].join(",");
    checked(&format!("fn f()->[u8;256]{{[{items}]}}"));
    type_error(
        &format!("fn f()->[u8;256]{{[{items},0u8]}}"),
        "buffer length exceeds 256",
    );
}

#[test]
fn precedence_and_postfix_calls() {
    let p = Program::load(
        "fn flag()->bool{false}
         fn value()->u32{10-3-2*2}
         fn zero()->u32{0}
         fn choose()->fn()->u32{value}
         fn other()->fn()->u32{zero}
         fn main()->u32{if !flag() || false && false {choose}else{other}()()}",
    )
    .unwrap();
    assert_eq!(p.reference_output().unwrap(), b"3\n");
}

#[test]
fn definition_names_and_visible_values_differ() {
    checked(
        "proof p(){true}
         fn f(f:u8)->u8{let p=f; p}
         fn main()->unit{print(\"\")}
         fn g(main:u8)->u8{main}",
    );
    checked("fn main()->u32{1} proof p(){main()==1}");
    type_error("proof p(){true} fn p()->u8{0u8}", "duplicate definition");
    type_error("fn x()->u8{0u8} fn g(x:u8)->u8{x}", "shadowed parameter");
    type_error("fn x()->u8{0u8} proof p(){let x=1; true}", "shadowed name");
}

#[test]
fn binding_scope_is_sequential_and_branch_local() {
    checked("fn f(a:bool)->u32{if a{let x=1; let y=x; y}else{let x=2; x}}");
    type_error("fn f()->u8{let x=x; x}", "unknown name 'x'");
    type_error(
        "fn f()->u32{if true{let x=1; x}else{x}}",
        "unknown name 'x'",
    );
    type_error(
        "fn f(a:u8)->u8{if true{let a=1u8; a}else{a}}",
        "shadowed name",
    );
}

#[test]
fn function_and_buffer_types_are_structural() {
    let defs = checked(
        "fn f(a:[u8;02],b:bool)->[u8;2]{a}
         fn g(x:[u8;2],y:bool)->[u8;002]{x}
         fn pick(b:bool)->fn([u8;2],bool)->[u8;2]{if b{f}else{g}}",
    );
    let expected = Type::Fn(vec![Type::Buffer(2), Type::Bool], Box::new(Type::Buffer(2)));
    assert_eq!(defs[2].body.ty.as_ref(), Some(&expected));
    assert_eq!(expected.to_string(), "fn([u8;2],bool)->[u8;2]");
    for other in ["fn(u8)->u8", "fn(bool,u8)->u8", "fn(u8,bool)->u32"] {
        type_error(
            &format!("fn f(x:fn(u8,bool)->u8)->{other}{{x}}"),
            "expected fn",
        );
    }
    type_error("fn f()->[u8;2]{[1u8]}", "expected [u8;2]");
    type_error("fn f(x:fn()->u8)->bool{x==x}", "scalar");
}

#[test]
fn worked_example_and_inference_failures() {
    fn check_example(doc: &str) {
        let doc = doc.replace("\r\n", "\n");
        let (_, rest) = doc.split_once("```veyra\n").unwrap();
        let (example, _) = rest.split_once("\n```").unwrap();
        let p = Program::load(example).unwrap();
        assert_eq!(p.reports.len(), 1);
        assert_eq!(p.defs[2].body.ty, Some(Type::Bool));
        type_error(&example.replace("[x, 0u8]", "[x, 0]"), "expected u8");
        type_error(&example.replace("(xs, 0)", "(xs, 0u8)"), "expected u32");
    }

    let lf = include_str!("../docs/grammar.md").replace("\r\n", "\n");
    check_example(&lf);
    check_example(&lf.replace('\n', "\r\n"));
    type_error(
        "fn f()->u8{let read=get; read([1u8],0)}",
        "unknown name 'get'",
    );
}

#[test]
fn typing_does_not_verify_or_require_a_hosted_entry() {
    let source = "proof p(){false}";
    checked(source);
    assert!(Program::load(source)
        .unwrap_err()
        .message
        .contains("counterexample"));
    assert!(Program::load("fn main(x:u8)->u8{x}")
        .unwrap()
        .entry()
        .is_err());
}

#[test]
fn reference_frontend_safeguards() {
    // Leave enough host stack to reach the configured guards in debug builds.
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let bindings = |count| {
                (0..count)
                    .map(|i| format!("let x{i}=0;"))
                    .collect::<String>()
            };
            checked(&format!("fn f()->u32{{{}0}}", bindings(256)));
            let error = parse(&format!("fn f()->u32{{{}0}}", bindings(257))).unwrap_err();
            assert!(error.message.contains("256 let bindings"));

            // The final expression starts at depth one.
            checked(&format!("fn f()->bool{{{}true}}", "!".repeat(255)));
            let error = parse(&format!("fn f()->bool{{{}true}}", "!".repeat(256))).unwrap_err();
            assert!(error.message.contains("source nesting limit"));

            // Three grouped chains reach inference depth 768 without
            // exceeding the separate parser limits. Grouping adds no AST node.
            let chain = "+1".repeat(256);
            let body = format!("((0{chain}){chain}){chain}");
            checked(&format!("fn f()->u32{{{body}}}"));
            type_error(
                &format!("fn f()->u32{{({body})+1}}"),
                "typechecking depth limit",
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn float_proofs_are_rejected_without_changing_integer_wrapping() {
    let source = "proof bad(){true || 1.1 == 1.1}";
    let diagnostic = Program::load(source).unwrap_err();
    assert_eq!(diagnostic.token.column, source.find('.').unwrap() + 1);
    assert!(diagnostic.message.contains("unexpected character"));
    for ty in ["f16", "bf16", "f32"] {
        let bad = format!("proof bad(x:{ty}){{true}}");
        assert!(Program::load(&bad).is_err());
    }
    let ok = Program::load(
        "proof bytes(x:u8){x+1u8-1u8==x} proof words(){4294967295u32+1u32==0u32}",
    )
    .unwrap();
    assert_eq!(ok.reports.len(), 2);
}
