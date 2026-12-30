// Compare separately exported parser and typechecker results. Only numeric
// IDs and fixed grammar tokens appear in generated proof commands.
use std::{collections::BTreeMap, env, fs};
use veyra::{Expr, Kind, Type};

fn list(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(";"))
}
fn ty(t: &Type) -> String {
    match t {
        Type::Bool => "Boolean".into(),
        Type::U8 => "U8".into(),
        Type::U32 => "U32".into(),
        Type::Buffer(n) => format!("(Bytes {n})"),
        Type::Fn(args, r) => format!("(Arrow {} {})", list(args.iter().map(ty)), ty(r)),
        Type::Unit => panic!("output-only programs are outside the pure judgment"),
    }
}
#[derive(Default)]
struct Symbols(BTreeMap<String, usize>);
impl Symbols {
    fn id(&mut self, s: &str) -> usize {
        let next = self.0.len();
        *self.0.entry(s.into()).or_insert(next)
    }
    fn render(&mut self, e: &Expr, checked: bool) -> String {
        let (node, local, suffix) = if checked {
            (
                "Ann",
                "Bound",
                format!(" {}", ty(e.ty.as_ref().expect("missing annotation"))),
            )
        } else {
            assert!(e.ty.is_none());
            ("Node", "Local", String::new())
        };
        let mut children: Vec<&Expr> = vec![];
        let form = match &e.kind {
            Kind::Literal(n, t) => format!("(Literal {} {n}%N)", ty(t)),
            Kind::Name(n) => format!("(Name {})", self.id(n)),
            Kind::Let(n, a, b) => {
                return format!(
                    "({local} {} {} {}{suffix})",
                    self.id(n),
                    self.render(a, checked),
                    self.render(b, checked)
                )
            }
            Kind::If(c, a, b) => {
                children = vec![c, a, b];
                "Conditional".into()
            }
            Kind::Buffer(xs) => {
                children.extend(xs);
                "ArrayLit".into()
            }
            Kind::Not(x) => {
                children.push(x);
                "Negation".into()
            }
            Kind::Binary(op, a, b) => {
                children = vec![a, b];
                match op.as_str() {
                    "+" | "-" | "*" | "/" | "%" => "Arithmetic",
                    "==" | "!=" => "Equality",
                    "<" | "<=" | ">" | ">=" => "Ordering",
                    "&&" | "||" => "Logic",
                    _ => panic!("unknown operator"),
                }
                .into()
            }
            Kind::Call(f, args) => {
                let get = matches!(&f.kind,Kind::Name(n) if n=="get");
                if get {
                    assert!(f.ty.is_none())
                } else {
                    children.push(f)
                }
                children.extend(args);
                if get { "Index" } else { "Apply" }.into()
            }
            Kind::Print(_) => panic!("print is outside the pure judgment"),
        };
        let xs = list(children.into_iter().map(|x| self.render(x, checked)));
        format!("({node} {form} {xs}{suffix})")
    }
}
fn main() {
    println!("From Coq Require Import List NArith. Require Import Typing. Import ListNotations.");
    let paths: Vec<_> = env::args().skip(1).collect();
    assert!(!paths.is_empty());
    for (idx, path) in paths.iter().enumerate() {
        let source = fs::read_to_string(path).unwrap();
        let raw = veyra::parse(&source).unwrap();
        let mut typed = raw.clone();
        veyra::typecheck(&mut typed).unwrap();
        let mut names = Symbols::default();
        let mut defs = vec![];
        for (before, after) in raw.iter().zip(&typed) {
            assert_eq!(
                (&before.name, &before.params, &before.result, before.proof),
                (&after.name, &after.params, &after.result, after.proof)
            );
            let name = names.id(&before.name);
            let args = list(
                before
                    .params
                    .iter()
                    .map(|(x, t)| format!("({}, {})", names.id(x), ty(t))),
            );
            let left = names.render(&before.body, false);
            let right = names.render(&after.body, true);
            defs.push(format!(
                "Decl {name} {} {args} {} {left} {right}",
                before.proof,
                ty(&before.result)
            ));
        }
        assert_eq!(raw.len(), typed.len());
        println!("Definition unit{idx} := {}.", list(defs.into_iter()));
        println!("Theorem checked{idx} : program empty [] unit{idx}.\nProof. unfold unit{idx}.");
        for _ in &raw {
            println!("eapply declaration_step; [simpl; intuition discriminate | vm_compute; reflexivity | vm_compute; reflexivity | vm_compute; reflexivity | reflexivity | ].");
        }
        println!("constructor. Qed. Print Assumptions checked{idx}.");
    }
}
