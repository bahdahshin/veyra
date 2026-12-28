use veyra::{
    backend::{emit, Mode},
    Expr,
    Kind::*,
    Program, Type,
};
struct Plan {
    next: usize,
    mode: Mode,
    tails: Vec<String>,
}
impl Plan {
    fn take(&mut self, n: usize) -> usize {
        let id = self.next;
        self.next = self.next.checked_add(n).unwrap();
        id
    }
    fn walk(&mut self, e: &Expr) {
        match &e.kind {
            Literal(..) | Name(..) | Print(..) => (),
            Buffer(items) => {
                for item in items {
                    self.take(1);
                    self.walk(item)
                }
            }
            Let(_, a, b) => {
                self.take(1);
                self.walk(a);
                self.walk(b)
            }
            Not(a) => self.walk(a),
            If(a, b, c) => {
                self.walk(a);
                self.walk(b);
                self.walk(c)
            }
            Binary(op, l, r) => {
                self.walk(l);
                self.walk(r);
                if op != "&&" && op != "||" {
                    self.take(2);
                }
            }
            Call(f, xs) if matches!(&f.kind,Name(s) if s=="get") => {
                let b = self.take(2);
                let i = b + 1;
                self.walk(&xs[0]);
                self.walk(&xs[1]);
                let Some(Type::Buffer(len)) = xs[0].ty else {
                    panic!()
                };
                let line = e.token.line;
                let col = e.token.column;
                let trap=match self.mode{
 Mode::Freestanding=>format!("unsafe {{ veyra_trap({line}u32,{col}u32) }}"),
 Mode::Hosted=>format!("{{ eprintln!(\"veyra runtime: {line}:{col}: buffer index out of bounds\"); std::process::exit(1) }}")
 };
                self.tails.push(format!("; if v{i}>={len}u32 {{ {trap}; }} unsafe {{ *v{b}.data.get_unchecked(v{i} as usize) }}"));
            }
            Call(f, xs) => {
                for x in std::iter::once(f.as_ref()).chain(xs) {
                    self.take(1);
                    self.walk(x)
                }
            }
        }
    }
    fn valid(&self, code: &str) -> bool {
        let mut ids = vec![];
        for binding in code.split("let v").skip(1) {
            let Ok(id) = binding.split([':', '=']).next().unwrap().parse::<usize>() else {
                return false;
            };
            ids.push(id);
        }
        ids.sort_unstable();
        ids.into_iter().eq(0..self.next)
            && code.matches("get_unchecked").count() == self.tails.len()
            && self.tails.iter().all(|t| code.matches(t).count() == 1)
    }
}
fn audit(src: &str, save: Option<&str>) {
    let p = Program::load(src).unwrap();
    for mode in [Mode::Hosted, Mode::Freestanding] {
        if mode == Mode::Hosted && p.entry().is_err() {
            continue;
        }
        if mode == Mode::Freestanding && p.defs.iter().any(|d| d.result == Type::Unit) {
            assert!(emit(&p, mode).is_err());
            continue;
        }
        let mut plan = Plan {
            next: 0,
            mode,
            tails: vec![],
        };
        for d in p.defs.iter().filter(|d| !d.proof) {
            plan.walk(&d.body);
        }
        let code = emit(&p, mode).unwrap();
        assert!(plan.valid(&code));
        if !plan.tails.is_empty() {
            assert!(!plan.valid(&code.replace(&plan.tails[0], &plan.tails[0].replace(">=", ">"))));
            assert!(!plan.valid(&code.replacen("get_unchecked(v", "get_unchecked(v9", 1)));
        }
        if let Some(path) = save {
            std::fs::write(format!("{path}/{mode:?}.rs"), code).unwrap();
        }
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap();
    let mut src = "fn main()->u32{0}".to_string();
    for n in 1..=256 {
        src +=
            &format!("fn f{n}(f:fn([u8;{n}])->[u8;{n}],x:[u8;{n}],i:u32)->u8{{get(f(x),i+1)}}\n");
    }
    audit(&src, Some(&out));
    for file in args {
        audit(&std::fs::read_to_string(file).unwrap(), None)
    }
}
