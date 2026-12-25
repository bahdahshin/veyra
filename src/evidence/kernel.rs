//! Separate big-step interpreter. A case must consume exactly its supplied
//! visit count and return true. No call into Program, verify or Evaluator.
use veyra::{Definition, Expr, Kind, Type, Value, Values, MAX_STEPS};

type Result<T> = std::result::Result<T, String>;

pub(super) fn check(defs: &[Definition], body: &Expr, env: &Values, steps: u64) -> Result<()> {
    if !(1..=MAX_STEPS).contains(&steps) {
        return Err("invalid case budget".into());
    }
    let mut state = State {
        defs,
        remaining: steps,
    };
    if !matches!(state.eval(body, env, 0)?, Value::Scalar(1)) {
        return Err("proposition did not return true".into());
    }
    if state.remaining != 0 {
        return Err("unused case steps".into());
    }
    Ok(())
}

struct State<'a> {
    defs: &'a [Definition],
    remaining: u64,
}

fn scalar(value: Value) -> Result<u32> {
    match value {
        Value::Scalar(n) => u32::try_from(n).map_err(|_| "invalid scalar".into()),
        _ => Err("expected scalar".into()),
    }
}

impl State<'_> {
    fn eval(&mut self, e: &Expr, env: &Values, depth: usize) -> Result<Value> {
        if depth > 768 || self.remaining == 0 {
            return Err("evaluation limit reached".into());
        }
        self.remaining -= 1;
        let next = depth + 1;
        match &e.kind {
            Kind::Print(_) => Err("output in proof".into()),
            Kind::Literal(n, _) => Ok(Value::Scalar(*n)),
            Kind::Name(n) => env
                .get(n)
                .cloned()
                .or_else(|| {
                    self.defs
                        .iter()
                        .position(|d| !d.proof && d.result != Type::Unit && d.name == *n)
                        .map(Value::Function)
                })
                .ok_or_else(|| "unknown name".into()),
            Kind::Let(n, rhs, body) => {
                let mut local = env.clone();
                local.insert(n.clone(), self.eval(rhs, env, next)?);
                self.eval(body, &local, next)
            }
            Kind::If(cond, yes, no) => {
                let branch = if scalar(self.eval(cond, env, next)?)? == 1 {
                    yes
                } else {
                    no
                };
                self.eval(branch, env, next)
            }
            Kind::Buffer(items) => {
                let mut bytes = Vec::with_capacity(items.len());
                for item in items {
                    bytes.push(
                        u8::try_from(scalar(self.eval(item, env, next)?)?)
                            .map_err(|_| "invalid byte")?,
                    );
                }
                Ok(Value::Buffer(bytes))
            }
            Kind::Not(x) => Ok(Value::Scalar(u64::from(
                scalar(self.eval(x, env, next)?)? == 0,
            ))),
            Kind::Binary(op, left, right) => {
                let a = scalar(self.eval(left, env, next)?)?;
                if (op == "&&" && a == 0) || (op == "||" && a == 1) {
                    return Ok(Value::Scalar(a.into()));
                }
                let b = scalar(self.eval(right, env, next)?)?;
                let value = match op.as_str() {
                    "+" => a.wrapping_add(b),
                    "-" => a.wrapping_sub(b),
                    "*" => a.wrapping_mul(b),
                    "/" => a.checked_div(b).ok_or("division by zero")?,
                    "%" => a.checked_rem(b).ok_or("remainder by zero")?,
                    "==" => (a == b) as u32,
                    "!=" => (a != b) as u32,
                    "<" => (a < b) as u32,
                    ">" => (a > b) as u32,
                    "<=" => (a <= b) as u32,
                    ">=" => (a >= b) as u32,
                    "&&" | "||" => b,
                    _ => return Err("unsupported operator".into()),
                };
                let result = if e.ty == Some(Type::U8) {
                    value % 256
                } else {
                    value
                };
                Ok(Value::Scalar(result.into()))
            }
            Kind::Call(f, args) if matches!(&f.kind, Kind::Name(n) if n == "get") => {
                let [buffer, index] = args.as_slice() else {
                    return Err("invalid get".into());
                };
                let Value::Buffer(bytes) = self.eval(buffer, env, next)? else {
                    return Err("expected buffer".into());
                };
                let i = scalar(self.eval(index, env, next)?)? as usize;
                Ok(Value::Scalar(
                    (*bytes.get(i).ok_or("index out of bounds")?).into(),
                ))
            }
            Kind::Call(f, args) => {
                let Value::Function(i) = self.eval(f, env, next)? else {
                    return Err("expected function".into());
                };
                let d = &self.defs[i];
                let mut local = Values::new();
                for ((name, _), arg) in d.params.iter().zip(args) {
                    local.insert(name.clone(), self.eval(arg, env, next)?);
                }
                self.eval(&d.body, &local, next)
            }
        }
    }
}
