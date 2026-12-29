// Emit only compiler-owned identifiers, constants and numeric data.
// Source text, names and certificate bytes must never become Coq commands.
use std::{collections::BTreeMap, env, fs};
use veyra::{Definition, Expr, Kind, Type, MAX_CASES, MAX_STEPS, VERSION};

struct Export<'a> {
    defs: &'a [Definition],
    next: usize,
}
type Scope = BTreeMap<String, String>;

impl Export<'_> {
    fn fresh(&mut self) -> String {
        self.next += 1;
        format!("local{}", self.next)
    }
    fn term(&mut self, e: &Expr, scope: &Scope, level: usize) -> String {
        let mut sub = |x| self.term(x, scope, level + 1);
        let site = e.token.line;
        let result = match &e.kind {
            Kind::Print(_) => panic!("output cannot be a proof expression"),
            Kind::Literal(n, _) => format!("number {n}%N"),
            Kind::Name(n) => format!("Return {}", scope.get(n).expect("typed name")),
            Kind::Not(x) => format!("cond {} (number 0) (number 1)", sub(x)),
            Kind::If(c, y, n) => format!("cond {} {} {}", sub(c), sub(y), sub(n)),
            Kind::Let(n, value, body) => {
                let a = sub(value);
                let name = self.fresh();
                let mut local = scope.clone();
                local.insert(n.clone(), name.clone());
                let b = self.term(body, &local, level + 1);
                format!("Bind {a} (fun {name} => {b})")
            }
            Kind::Binary(op, l, r) => {
                let tag = match op.as_str() {
                    "+" => "Add",
                    "-" => "Sub",
                    "*" => "Mul",
                    "/" => "Div",
                    "%" => "Rem",
                    "==" => "Eq",
                    "!=" => "Ne",
                    "<" => "Lt",
                    "<=" => "Le",
                    ">" => "Gt",
                    ">=" => "Ge",
                    "&&" => "And",
                    "||" => "Or",
                    _ => panic!("unknown operator"),
                };
                let width = if e.ty == Some(Type::U8) { 8 } else { 32 };
                format!("Bind {} (binary {tag} {width}%N {site} {})", sub(l), sub(r))
            }
            Kind::Buffer(items) => {
                let terms: Vec<_> = items.iter().map(sub).collect();
                let locals: Vec<_> = items.iter().map(|_| self.fresh()).collect();
                let init = format!("Return (Buffer [{}])", locals.join(";"));
                terms
                    .iter()
                    .zip(locals)
                    .rev()
                    .fold(init, |b, (a, n)| format!("scalar {a} (fun {n} => {b})"))
            }
            Kind::Call(f, args) if matches!(&f.kind,Kind::Name(n) if n=="get") => {
                format!("readByte {site} {} {}", sub(&args[0]), sub(&args[1]))
            }
            Kind::Call(f, args) => {
                let callee = sub(f);
                let terms: Vec<_> = args.iter().map(sub).collect();
                let names: Vec<_> = args.iter().map(|_| self.fresh()).collect();
                let mut arms = String::new();
                for (i, d) in self.defs.iter().enumerate() {
                    if d.proof || d.result == Type::Unit {
                        continue;
                    }
                    let sig = Type::Fn(
                        d.params.iter().map(|p| p.1.clone()).collect(),
                        Box::new(d.result.clone()),
                    );
                    if f.ty.as_ref() == Some(&sig) {
                        arms += &format!(
                            "| Function {i} => def{i} (depth + {}) {} ",
                            level + 1,
                            names.join(" ")
                        );
                    }
                }
                let k = format!(
                    "match callee{} with {arms}| _ => Trap {site} end",
                    self.next
                );
                let call = terms
                    .iter()
                    .zip(names)
                    .rev()
                    .fold(k, |b, (a, n)| format!("Bind {a} (fun {n} => {b})"));
                let id = self.next;
                format!("Bind {callee} (fun callee{id} => {call})")
            }
        };
        format!("(Visit (depth + {level}) ({result}))")
    }
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let source = fs::read_to_string(&args[1]).unwrap();
    let packet = fs::read(&args[2]).unwrap();
    let prefix = format!("Veyra {VERSION} finite-v1 {}\n{source}", source.len());
    let (_, records) = packet.split_at(prefix.len());
    assert_eq!(records.len() % 8, 0);
    let costs = records
        .chunks_exact(8)
        .map(|b| {
            let n = u64::from_le_bytes(b.try_into().unwrap());
            assert!(n <= MAX_STEPS);
            n.to_string()
        })
        .collect::<Vec<_>>();
    let mut defs = veyra::parse(&source).unwrap();
    veyra::typecheck(&mut defs).unwrap();
    println!(
        "From Coq Require Import List NArith. Require Import Replay Core Wire. Import ListNotations."
    );
    let mut globals = Scope::new();
    let mut laws = vec![];
    for (i, d) in defs.iter().enumerate() {
        if d.result == Type::Unit {
            continue;
        }
        let mut local = globals.clone();
        let mut params = String::new();
        for (j, (n, _)) in d.params.iter().enumerate() {
            params += &format!(" (p{j}:value)");
            local.insert(n.clone(), format!("p{j}"));
        }
        let term = Export {
            defs: &defs[..i],
            next: 0,
        }
        .term(&d.body, &local, 0);
        println!("Definition def{i} (depth:nat){params} : tree := {term}.");
        if d.proof {
            let shape = d
                .params
                .iter()
                .rev()
                .map(|p| match p.1 {
                    Type::U8 => "Byte",
                    Type::Bool => "Bit",
                    _ => panic!("unsupported domain"),
                })
                .collect::<Vec<_>>()
                .join(";");
            let actual = (0..d.params.len())
                .rev()
                .map(|j| format!("(Scalar (N.of_nat (nth {j} xs 0)))"))
                .collect::<Vec<_>>()
                .join(" ");
            laws.push(format!("Law [{shape}] (fun xs => def{i} 0 {actual})"));
        } else {
            globals.insert(d.name.clone(), format!("(Function {i})"));
        }
    }
    let bytes = |b: &[u8]| {
        b.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(";")
    };
    println!(
        "Definition expected : list nat := [{}].",
        bytes(prefix.as_bytes())
    );
    let chunks = packet
        .chunks(64)
        .map(|b| format!("[{}]", bytes(b)))
        .collect::<Vec<_>>()
        .join(";");
    println!("Definition supplied : list nat := concat [{chunks}].");
    println!("Definition declarations := [{}].", laws.join(";"));
    println!("Definition words : list nat := [{}].", costs.join(";"));
    println!("Definition budget := {MAX_STEPS}. Definition maximum := {MAX_CASES}.");
    println!("Lemma accepted : wire 768 budget maximum expected supplied declarations words = true. Proof. vm_compute. reflexivity. Qed.");
    println!("Theorem all_cases : forall p, In p declarations -> forall xs, legal (shape p) xs -> exists c, In c words /\\ good 768 budget (body p xs) c.");
    println!("Proof. intros p I. exact (proj2 (proj2 (proj2 (proj2 (wire_sound _ _ _ _ _ _ _ accepted)))) p I). Qed. Print Assumptions all_cases.");
}
