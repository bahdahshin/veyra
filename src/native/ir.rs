//! Deterministic SSA generation. All identifiers are compiler generated
//! except for the ASCII source names in the reserved vy_fn_ namespace.
use super::{Mode, Program};
use std::collections::BTreeMap;
use veyra::{Definition, Expr, Kind, Type};
type Env = BTreeMap<String, String>;
type Emit = Result<String, String>;
fn ty(t: &Type) -> String {
    match t {
        Type::Bool => "i1".into(),
        Type::U8 => "i8".into(),
        Type::U32 => "i32".into(),
        Type::Buffer(n) => format!("[{n} x i8]"),
        Type::Fn(..) => "ptr".into(),
        Type::Unit => "void".into(),
    }
}
fn inferred(e: &Expr) -> &Type {
    e.ty.as_ref().expect("verified expression")
}
struct Builder {
    mode: Mode,
    code: String,
    globals: String,
    next: usize,
    block: String,
}
impl Builder {
    fn message(&mut self, func: &str, text: &str) {
        let name = self.fresh();
        let n = text.len();
        let bytes = text
            .bytes()
            .map(|b| format!("\\{b:02X}"))
            .collect::<String>();
        self.globals += &format!("@{name} = private constant [{n} x i8] c\"{bytes}\"\n");
        self.line(&format!("call void @{func}(ptr @{name}, i64 {n})"))
    }
    fn fresh(&mut self) -> String {
        self.next += 1;
        format!("v{}", self.next)
    }
    fn line(&mut self, s: &str) {
        self.code += &format!("  {s}\n")
    }
    fn val(&mut self, s: String) -> String {
        let r = format!("%{}", self.fresh());
        self.line(&format!("{r} = {s}"));
        r
    }
    fn label(&mut self, l: &str) {
        self.block = l.into();
        self.code += &format!("{l}:\n")
    }
    fn guard(&mut self, bad: String, e: &Expr, reason: &str) -> Result<(), String> {
        let fail = self.fresh();
        let pass = self.fresh();
        self.line(&format!("br i1 {bad}, label %{fail}, label %{pass}"));
        self.label(&fail);
        let (line, col) = (e.token.line, e.token.column);
        if self.mode == Mode::Freestanding {
            u32::try_from(line)
                .and_then(|_| u32::try_from(col))
                .map_err(|_| "trap coordinates exceed u32")?;
            self.line(&format!("call void @veyra_trap(i32 {line}, i32 {col})"))
        } else {
            self.message("fatal", &format!("veyra runtime: {line}:{col}: {reason}\n"))
        }
        self.line("unreachable");
        self.label(&pass);
        Ok(())
    }
    // None represents the constant shortcut on an && or || edge.
    fn branch(
        &mut self,
        cond: String,
        yes: Option<&Expr>,
        no: Option<&Expr>,
        t: &Type,
        env: &Env,
    ) -> Emit {
        let a = self.fresh();
        let b = self.fresh();
        let join = self.fresh();
        self.line(&format!("br i1 {cond}, label %{a}, label %{b}"));
        self.label(&a);
        let x = if let Some(e) = yes {
            self.expr(e, env)?
        } else {
            "true".into()
        };
        let px = self.block.clone();
        self.line(&format!("br label %{join}"));
        self.label(&b);
        let y = if let Some(e) = no {
            self.expr(e, env)?
        } else {
            "false".into()
        };
        let py = self.block.clone();
        self.line(&format!("br label %{join}"));
        self.label(&join);
        Ok(self.val(format!("phi {} [ {x}, %{px} ], [ {y}, %{py} ]", ty(t))))
    }
    fn expr(&mut self, e: &Expr, env: &Env) -> Emit {
        Ok(match &e.kind {
            Kind::Literal(n, _) => n.to_string(),
            Kind::Name(n) => env.get(n).cloned().unwrap_or_else(|| format!("@vy_fn_{n}")),
            Kind::Let(n, x, body) => {
                let mut scope = env.clone();
                scope.insert(n.clone(), self.expr(x, env)?);
                self.expr(body, &scope)?
            }
            Kind::If(c, x, y) => {
                let cond = self.expr(c, env)?;
                self.branch(cond, Some(x), Some(y), inferred(e), env)?
            }
            Kind::Not(x) => {
                let v = self.expr(x, env)?;
                self.val(format!("xor i1 {v}, true"))
            }
            Kind::Binary(op, x, y) => {
                let a = self.expr(x, env)?;
                if op == "&&" {
                    return self.branch(a, Some(y), None, &Type::Bool, env);
                }
                if op == "||" {
                    return self.branch(a, None, Some(y), &Type::Bool, env);
                }
                let b = self.expr(y, env)?;
                let t = ty(inferred(x));
                let instr = match op.as_str() {
                    "+" => "add",
                    "-" => "sub",
                    "*" => "mul",
                    "/" => "udiv",
                    "%" => "urem",
                    "==" => "icmp eq",
                    "!=" => "icmp ne",
                    "<" => "icmp ult",
                    "<=" => "icmp ule",
                    ">" => "icmp ugt",
                    ">=" => "icmp uge",
                    _ => return Err(format!("unsupported operator {op}")),
                };
                if matches!(op.as_str(), "/" | "%") {
                    let bad = self.val(format!("icmp eq {t} {b}, 0"));
                    self.guard(bad, e, "division by zero")?
                }
                self.val(format!("{instr} {t} {a}, {b}"))
            }
            Kind::Buffer(items) => {
                let mut v = String::from("zeroinitializer");
                for (i, item) in items.iter().enumerate() {
                    let x = self.expr(item, env)?;
                    v = self.val(format!("insertvalue {} {v}, i8 {x}, {i}", ty(inferred(e))));
                }
                v
            }
            Kind::Call(f, args) if matches!(&f.kind,Kind::Name(n) if n=="get") => {
                let Type::Buffer(n) = inferred(&args[0]) else {
                    return Err("invalid buffer type".into());
                };
                let buf = self.expr(&args[0], env)?;
                let index = self.expr(&args[1], env)?;
                let bad = self.val(format!("icmp uge i32 {index}, {n}"));
                self.guard(bad, e, "buffer index out of bounds")?;
                let slot = self.val(format!("alloca [{n} x i8], align 1"));
                self.line(&format!("store [{n} x i8] {buf}, ptr {slot}, align 1"));
                let offset = self.val(format!("zext i32 {index} to i64"));
                let addr = self.val(format!("getelementptr i8, ptr {slot}, i64 {offset}"));
                self.val(format!("load i8, ptr {addr}, align 1"))
            }
            Kind::Call(f, args) => self.call(f, args, env, inferred(e))?,
            Kind::Print(text) => {
                self.message("output", text);
                String::new()
            }
        })
    }
    // The aggregate and its integer carrier share the same little-endian bytes.
    // Allocate the carrier to accommodate any ABI tail padding.
    fn convert(&mut self, v: &str, t: &Type, pack: bool) -> String {
        if !matches!(t, Type::Buffer(_)) {
            return v.into();
        }
        let mem = ty(t);
        let reg = carrier(t);
        let ptr = self.val(format!("alloca {reg}, align 8"));
        let (src, dst) = if pack { (mem, reg) } else { (reg, mem) };
        self.line(&format!("store {src} {v}, ptr {ptr}, align 1"));
        self.val(format!("load {dst}, ptr {ptr}, align 1"))
    }
    fn call(&mut self, f: &Expr, args: &[Expr], env: &Env, r: &Type) -> Emit {
        let callee = self.expr(f, env)?;
        let mut abi = Abi::new(r);
        let mut actual = vec![];
        let slot = if large(r) {
            let s = self.val(format!("alloca {}, align 8", ty(r)));
            actual.push(format!("ptr sret({}) align 1 {s}", ty(r)));
            Some(s)
        } else {
            None
        };
        for a in args {
            let t = inferred(a);
            let v = self.expr(a, env)?;
            let (sig, memory) = abi.param(t);
            let arg = if memory {
                let s = self.val(format!("alloca {}, align 8", ty(t)));
                self.line(&format!("store {} {v}, ptr {s}, align 8", ty(t)));
                s
            } else {
                self.convert(&v, t, true)
            };
            actual.push(format!("{sig} {arg}"));
        }
        let call = format!("call {} {callee}({})", result(r), actual.join(", "));
        Ok(if let Some(s) = slot {
            self.line(&call);
            self.val(format!("load {}, ptr {s}, align 1", ty(r)))
        } else {
            let v = self.val(call);
            self.convert(&v, r, false)
        })
    }
    fn definition(&mut self, d: &Definition) -> Result<(), String> {
        let r = &d.result;
        let mut abi = Abi::new(r);
        let mut formal = vec![];
        if large(r) {
            formal.push(format!("ptr sret({}) align 1 %out", ty(r)))
        }
        let mut memory = vec![];
        for (i, (_, t)) in d.params.iter().enumerate() {
            let (sig, m) = abi.param(t);
            formal.push(format!("{sig} %p{i}"));
            memory.push(m)
        }
        let attrs = if self.mode == Mode::Freestanding {
            " noredzone nounwind"
        } else {
            ""
        };
        self.code += &format!(
            "define {} @vy_fn_{}({}){attrs} {{\n",
            result(r),
            d.name,
            formal.join(", ")
        );
        self.label("entry");
        let mut env = Env::new();
        for (i, (name, t)) in d.params.iter().enumerate() {
            let arg = if memory[i] {
                self.val(format!("load {}, ptr %p{i}, align 1", ty(t)))
            } else {
                self.convert(&format!("%p{i}"), t, false)
            };
            env.insert(name.clone(), arg);
        }
        let v = self.expr(&d.body, &env)?;
        if large(r) {
            self.line(&format!("store {} {v}, ptr %out, align 1", ty(r)));
            self.line("ret void")
        } else if *r == Type::Unit {
            self.line("ret void")
        } else {
            let x = self.convert(&v, r, true);
            self.line(&format!("ret {} {x}", carrier(r)))
        }
        self.code += "}\n";
        Ok(())
    }
}
fn large(t: &Type) -> bool {
    matches!(t,Type::Buffer(n) if *n>16)
}
fn carrier(t: &Type) -> String {
    match t {
        Type::Buffer(n) if *n <= 8 => format!("i{}", n * 8),
        Type::Buffer(n) if *n <= 16 => format!("{{ i64, i{} }}", 8 * (n - 8)),
        _ => ty(t),
    }
}
fn result(t: &Type) -> String {
    if large(t) {
        "void".into()
    } else if matches!(t, Type::Bool | Type::U8) {
        format!("zeroext {}", ty(t))
    } else {
        carrier(t)
    }
}
// SysV x86-64 has six integer argument registers. A two-word
// aggregate that cannot fit rolls back without consuming a register.
struct Abi {
    left: usize,
}
impl Abi {
    fn new(r: &Type) -> Self {
        Self {
            left: if large(r) { 5 } else { 6 },
        }
    }
    fn param(&mut self, t: &Type) -> (String, bool) {
        let words = if let Type::Buffer(n) = t {
            n.div_ceil(8)
        } else {
            1
        };
        if large(t) || (words == 2 && self.left < 2) {
            return (format!("ptr byval({}) align 8", ty(t)), true);
        }
        self.left = self.left.saturating_sub(words);
        if matches!(t, Type::U8 | Type::Bool) {
            (format!("{} zeroext", ty(t)), false)
        } else {
            (carrier(t), false)
        }
    }
}
pub(super) fn lower(p: &Program, mode: Mode) -> Emit {
    let target = if mode == Mode::Hosted {
        "x86_64-unknown-linux-gnu"
    } else {
        "x86_64-unknown-none"
    };
    let mut b=Builder{mode,code:String::new(),next:0,block:String::new(),globals:format!("source_filename = \"veyra\"\ntarget datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\ntarget triple = \"{target}\"\n")};
    b.globals += if mode == Mode::Hosted {
        include_str!("runtime.ll")
    } else {
        "declare void @veyra_trap(i32, i32) noreturn nounwind\n"
    };
    for d in p.defs.iter().filter(|d| !d.proof) {
        b.definition(d)?
    }
    if mode == Mode::Hosted {
        b.code += "define i32 @main() {\n  call ptr @signal(i32 13, ptr inttoptr (i64 1 to ptr))\n";
        b.code += if p.entry().map_err(|e| e.to_string())?.result == Type::Unit {
            "  call void @vy_fn_main()\n"
        } else {
            "  %x = call i32 @vy_fn_main()\n  call void @decimal(i32 %x)\n"
        };
        b.code += "  ret i32 0\n}\n";
    }
    Ok(b.globals + &b.code)
}
