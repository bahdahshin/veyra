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
            self.code += &format!("  ; {line}:{col}: {reason}\n");
            self.line("call void @llvm.trap()")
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
            _ => {
                return Err(format!(
                    "{}:{}: unsupported LLVM expression",
                    e.token.line, e.token.column
                ))
            }
        })
    }
    fn definition(&mut self, d: &Definition) -> Result<(), String> {
        if !d.params.is_empty() || d.result != Type::U32 {
            return Err("only parameterless u32 functions supported".into());
        }
        self.code += &format!("define i32 @vy_fn_{}() {{\n", d.name);
        self.label("entry");
        let v = self.expr(&d.body, &Env::new())?;
        self.line(&format!("ret i32 {v}"));
        self.code += "}\n";
        Ok(())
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
        "declare void @llvm.trap()\n"
    } else {
        "declare void @veyra_trap(i32, i32) noreturn nounwind\n"
    };
    for d in p.defs.iter().filter(|d| !d.proof) {
        b.definition(d)?
    }
    Ok(b.globals + &b.code)
}
