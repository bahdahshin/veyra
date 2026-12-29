//! Rust-native code generation. Both modes consume the same verified typed AST.
use crate::{error, Definition, Expr, Kind, Program, Result, Type, VERSION};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Hosted,
    Freestanding,
}
// Reserve disjoint namespaces for source functions, ABI structs, parameters
// and local temporaries. Definitions and uses share the same spelling.
fn symbol(name: &str) -> String {
    format!("vy_fn_{name}")
}
fn buffer_name(length: usize) -> String {
    format!("VyBuf{length}")
}
fn parameter(index: usize) -> String {
    format!("p{index}")
}
fn rust_type(t: &Type) -> String {
    match t {
        Type::U8 => "u8".into(),
        Type::U32 => "u32".into(),
        Type::Bool => "bool".into(),
        Type::Unit => "()".into(),
        Type::Buffer(n) => buffer_name(*n),
        Type::Fn(params, result) => format!(
            "extern \"C\" fn({}) -> {}",
            params.iter().map(rust_type).collect::<Vec<_>>().join(","),
            rust_type(result)
        ),
    }
}
fn buffers(t: &Type, out: &mut BTreeSet<usize>) {
    match t {
        Type::Buffer(n) => {
            out.insert(*n);
        }
        Type::Fn(p, r) => {
            for t in p {
                buffers(t, out);
            }
            buffers(r, out);
        }
        _ => {}
    }
}
fn expression_buffers(e: &Expr, out: &mut BTreeSet<usize>) {
    if let Some(t) = &e.ty {
        buffers(t, out);
    }
    match &e.kind {
        Kind::Buffer(v) => {
            for e in v {
                expression_buffers(e, out);
            }
        }
        Kind::Let(_, a, b) | Kind::Binary(_, a, b) => {
            expression_buffers(a, out);
            expression_buffers(b, out);
        }
        Kind::If(a, b, c) => {
            expression_buffers(a, out);
            expression_buffers(b, out);
            expression_buffers(c, out);
        }
        Kind::Not(a) => expression_buffers(a, out),
        Kind::Call(f, args) => {
            expression_buffers(f, out);
            for a in args {
                expression_buffers(a, out);
            }
        }
        _ => {}
    }
}
struct Generator {
    counter: usize,
    mode: Mode,
}
impl Generator {
    fn fresh(&mut self) -> String {
        let name = format!("v{}", self.counter);
        self.counter += 1;
        name
    }
    fn trap(&self, e: &Expr, message: &str) -> String {
        let (line, col) = (e.token.line, e.token.column);
        if self.mode == Mode::Freestanding {
            format!("unsafe {{ veyra_trap({line}u32,{col}u32) }}")
        } else {
            format!("{{ eprintln!(\"veyra runtime: {line}:{col}: {message}\"); std::process::exit(1) }}")
        }
    }
    fn expr(&mut self, e: &Expr, env: &BTreeMap<String, String>) -> String {
        let ty = rust_type(e.ty.as_ref().expect("typed expression"));
        match &e.kind {
            Kind::Literal(n, t) => {
                if *t == Type::Bool {
                    (n != &0).to_string()
                } else {
                    format!("{n}{}", rust_type(t))
                }
            }
            Kind::Name(n) => env.get(n).cloned().unwrap_or_else(|| symbol(n)),
            Kind::Buffer(items) => {
                let mut bindings = String::new();
                let mut names = vec![];
                for e in items {
                    let name = self.fresh();
                    let value = self.expr(e, env);
                    bindings += &format!("let {name}:u8={value};\n");
                    names.push(name);
                }
                format!("{{ {bindings}{ty} {{ data:[{}] }} }}", names.join(","))
            }
            Kind::Let(name, val, body) => {
                let binding = self.fresh();
                let value = self.expr(val, env);
                let mut local = env.clone();
                local.insert(name.clone(), binding.clone());
                let body = self.expr(body, &local);
                format!(
                    "{{ let {binding}:{}={value}; {body} }}",
                    rust_type(val.ty.as_ref().unwrap())
                )
            }
            Kind::If(c, y, n) => {
                let cond = self.expr(c, env);
                let yes = self.expr(y, env);
                let no = self.expr(n, env);
                format!("{{ let r:{ty}=if {cond} {{ {yes} }} else {{ {no} }}; r }}")
            }
            Kind::Not(v) => format!("!({})", self.expr(v, env)),
            Kind::Binary(op, l, r) => {
                let left = self.expr(l, env);
                let right = self.expr(r, env);
                if op == "&&" || op == "||" {
                    return format!("(({left}) {op} ({right}))");
                }
                let ln = self.fresh();
                let rn = self.fresh();
                let lt = rust_type(l.ty.as_ref().unwrap());
                let result = match op.as_str() {
                    "+" => format!("{ln}.wrapping_add({rn})"),
                    "-" => format!("{ln}.wrapping_sub({rn})"),
                    "*" => format!("{ln}.wrapping_mul({rn})"),
                    "/" | "%" => format!(
                        "{{ if {rn}==0 {{ {}; }} {ln} {op} {rn} }}",
                        self.trap(e, "division by zero")
                    ),
                    _ => format!("{ln} {op} {rn}"),
                };
                format!("{{ let {ln}:{lt}={left}; let {rn}:{lt}={right}; {result} }}")
            }
            Kind::Call(f, args) => {
                if matches!(&f.kind,Kind::Name(n) if n=="get") {
                    let b = self.fresh();
                    let i = self.fresh();
                    let buf = self.expr(&args[0], env);
                    let idx = self.expr(&args[1], env);
                    let Type::Buffer(n) = args[0].ty.as_ref().unwrap() else {
                        unreachable!()
                    };
                    // Safety: length is the type's fixed array length; index is immutable
                    // and checked immediately before reading. No reference escapes.
                    format!("{{ let {b}={buf}; let {i}:u32={idx}; if {i}>={n}u32 {{ {}; }} unsafe {{ *{b}.data.get_unchecked({i} as usize) }} }}",self.trap(e,"buffer index out of bounds"))
                } else {
                    let callee = self.fresh();
                    let value = self.expr(f, env);
                    let mut bindings = format!(
                        "let {callee}:{}={value};\n",
                        rust_type(f.ty.as_ref().unwrap())
                    );
                    let mut names = vec![];
                    for arg in args {
                        let name = self.fresh();
                        let value = self.expr(arg, env);
                        bindings += &format!(
                            "let {name}:{}={value};\n",
                            rust_type(arg.ty.as_ref().unwrap())
                        );
                        names.push(name);
                    }
                    format!("{{ {bindings}{callee}({}) }}", names.join(","))
                }
            }
            Kind::Print(text) => {
                assert_eq!(self.mode, Mode::Hosted);
                let bytes = text
                    .as_bytes()
                    .iter()
                    .map(|b| format!("{b}u8"))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{{ use std::io::Write; if std::io::stdout().write_all(&[{bytes}]).is_err() {{ eprintln!(\"veyra runtime: output failed\"); std::process::exit(1); }} }}")
            }
        }
    }
    fn definition(&mut self, d: &Definition) -> String {
        let env = d
            .params
            .iter()
            .enumerate()
            .map(|(i, (n, _))| (n.clone(), parameter(i)))
            .collect();
        let params = d
            .params
            .iter()
            .enumerate()
            .map(|(i, (_, t))| format!("{}:{}", parameter(i), rust_type(t)))
            .collect::<Vec<_>>()
            .join(",");
        let body = self.expr(&d.body, &env);
        format!(
            "#[no_mangle]\npub extern \"C\" fn {}({params}) -> {} {{ {body} }}\n",
            symbol(&d.name),
            rust_type(&d.result)
        )
    }
}
pub fn validate(program: &Program, mode: Mode) -> Result<()> {
    if mode == Mode::Hosted {
        program.entry()?;
    }
    if mode == Mode::Freestanding {
        if let Some(d) = program
            .defs
            .iter()
            .find(|d| !d.proof && d.result == Type::Unit)
        {
            return Err(error(&d.token,"freestanding objects cannot contain hosted output","Remove the output-only main from this library; provide console/device I/O in the embedding system."));
        }
    }
    Ok(())
}
pub fn emit(program: &Program, mode: Mode) -> Result<String> {
    validate(program, mode)?;
    let mut out = format!("// Generated by Veyra {VERSION} after typechecking and finite verification.\n#![allow(unused_variables, unused_parens, dead_code)]\n");
    if mode == Mode::Freestanding {
        out += "#![no_std]\nextern \"C\" { fn veyra_trap(line:u32, column:u32) -> !; }\n";
    }
    let mut types = BTreeSet::new();
    for d in program.defs.iter().filter(|d| !d.proof) {
        buffers(&d.result, &mut types);
        for (_, t) in &d.params {
            buffers(t, &mut types);
        }
        expression_buffers(&d.body, &mut types);
    }
    for n in types {
        out += &format!(
            "#[repr(C)]\n#[derive(Clone,Copy)]\npub struct {} {{ pub data:[u8;{n}] }}\n",
            buffer_name(n)
        );
    }
    let mut gen = Generator { counter: 0, mode };
    for d in program.defs.iter().filter(|d| !d.proof) {
        out += &gen.definition(d);
    }
    if mode == Mode::Hosted {
        let main = program.entry()?;
        let output = if main.result == Type::Unit {
            format!("{}();", symbol("main"))
        } else {
            format!("println!(\"{{}}\",{}());", symbol("main"))
        };
        out+=&format!("fn main() {{ {output} use std::io::Write; if std::io::stdout().flush().is_err() {{ eprintln!(\"veyra runtime: output failed\"); std::process::exit(1); }} }}\n");
    }
    Ok(out)
}
