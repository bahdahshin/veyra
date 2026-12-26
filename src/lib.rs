//! Veyra's typed pure core and exhaustive finite verifier. No external crates.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAX_CASES: u64 = 65_536;
pub const MAX_STEPS: u64 = 1_000_000;

#[derive(Clone, Debug, Default)]
pub struct Token {
    pub text: String,
    pub line: usize,
    pub column: usize,
}
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub token: Token,
    pub message: String,
    pub help: String,
}
impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}\nhelp: {}",
            self.token.line, self.token.column, self.message, self.help
        )
    }
}
impl std::error::Error for Diagnostic {}
pub type Result<T> = std::result::Result<T, Diagnostic>;
fn error(t: &Token, message: impl Into<String>, help: impl Into<String>) -> Diagnostic {
    Diagnostic {
        token: t.clone(),
        message: message.into(),
        help: help.into(),
    }
}
fn syntax(t: &Token, message: impl Into<String>) -> Diagnostic {
    error(t, message, "See docs/language.md for the supported grammar; bodies end with a value, not a return statement.")
}
fn alpha(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}
fn reserved(s: &str) -> bool {
    matches!(
        s,
        "fn" | "proof"
            | "let"
            | "if"
            | "else"
            | "true"
            | "false"
            | "get"
            | "bool"
            | "u8"
            | "u32"
            | "unit"
            | "print"
    )
}
fn lex(source: &str) -> Result<Vec<Token>> {
    let s = source.as_bytes();
    let (mut i, mut line, mut col) = (0, 1, 1);
    let mut tokens = Vec::new();
    while i < s.len() {
        if s[i].is_ascii_whitespace() {
            if s[i] == b'\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
            continue;
        }
        if source[i..].starts_with("//") {
            while i < s.len() && s[i] != b'\n' {
                i += 1;
                col += 1;
            }
            continue;
        }
        let start = i;
        let t = Token {
            text: String::new(),
            line,
            column: col,
        };
        if s[i] == b'"' {
            i += 1;
            let mut closed = false;
            while i < s.len() {
                if matches!(s[i], b'\n' | b'\r') {
                    return Err(syntax(&t, "unterminated string literal"));
                }
                if s[i] == b'"' {
                    i += 1;
                    closed = true;
                    break;
                }
                if s[i] == b'\\' {
                    i += 1;
                    if i == s.len() {
                        break;
                    }
                }
                i += 1;
            }
            if !closed {
                return Err(syntax(&t, "unterminated string literal"));
            }
        } else if alpha(s[i]) {
            i += 1;
            while i < s.len() && (alpha(s[i]) || s[i].is_ascii_digit()) {
                i += 1;
            }
        } else if s[i].is_ascii_digit() {
            i += 1;
            while i < s.len() && s[i].is_ascii_digit() {
                i += 1;
            }
            if source[i..].starts_with("u8") {
                i += 2;
            } else if source[i..].starts_with("u32") {
                i += 3;
            }
        } else if ["->", "==", "!=", "<=", ">=", "&&", "||"]
            .iter()
            .any(|op| source[i..].starts_with(op))
        {
            i += 2;
        } else if b"(){}[],;:+*/%<>=!-".contains(&s[i]) {
            i += 1;
        } else {
            return Err(syntax(
                &t,
                "unexpected character; identifiers use ASCII letters, digits and underscores",
            ));
        }
        tokens.push(Token {
            text: source[start..i].into(),
            ..t
        });
        col += source[start..i].chars().count();
    }
    tokens.push(Token {
        text: "<eof>".into(),
        line,
        column: col,
    });
    Ok(tokens)
}
fn decode_string(t: &Token) -> Result<String> {
    let s = t.text.as_bytes();
    let mut result = String::new();
    let mut i = 1;
    fn hex(s: &[u8], i: &mut usize, t: &Token) -> Result<u32> {
        let mut n = 0;
        for _ in 0..4 {
            let c = *s
                .get(*i)
                .ok_or_else(|| syntax(t, "incomplete Unicode escape"))?;
            *i += 1;
            n = n * 16
                + (c as char)
                    .to_digit(16)
                    .ok_or_else(|| syntax(t, "invalid Unicode escape"))?;
        }
        Ok(n)
    }
    while i < s.len() - 1 {
        if s[i] < 32 {
            return Err(syntax(t, "raw control character in string; use an escape"));
        }
        if s[i] != b'\\' {
            let c = t.text[i..].chars().next().unwrap();
            result.push(c);
            i += c.len_utf8();
            continue;
        }
        i += 1;
        let e = s[i];
        i += 1;
        match e {
            b'"' | b'\\' | b'/' => result.push(e as char),
            b'b' => result.push('\x08'),
            b'f' => result.push('\x0c'),
            b'n' => result.push('\n'),
            b'r' => result.push('\r'),
            b't' => result.push('\t'),
            b'u' => {
                let mut cp = hex(s, &mut i, t)?;
                if (0xd800..=0xdbff).contains(&cp) {
                    if s.get(i..i + 2) != Some(b"\\u") {
                        return Err(syntax(t, "unpaired Unicode surrogate"));
                    }
                    i += 2;
                    let lo = hex(s, &mut i, t)?;
                    if !(0xdc00..=0xdfff).contains(&lo) {
                        return Err(syntax(t, "unpaired Unicode surrogate"));
                    }
                    cp = 0x10000 + ((cp - 0xd800) << 10) + (lo - 0xdc00);
                }
                result
                    .push(char::from_u32(cp).ok_or_else(|| {
                        syntax(t, "invalid Unicode scalar or unpaired surrogate")
                    })?);
            }
            _ => return Err(syntax(t, "invalid string escape")),
        }
    }
    Ok(result)
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Type {
    U8,
    U32,
    Bool,
    Buffer(usize),
    Fn(Vec<Type>, Box<Type>),
    Unit,
}
impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::U8 => write!(f, "u8"),
            Self::U32 => write!(f, "u32"),
            Self::Bool => write!(f, "bool"),
            Self::Unit => write!(f, "unit"),
            Self::Buffer(n) => write!(f, "[u8;{n}]"),
            Self::Fn(p, r) => write!(
                f,
                "fn({})->{r}",
                p.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }
}
impl Type {
    fn numeric(&self) -> bool {
        matches!(self, Self::U8 | Self::U32)
    }
}
#[derive(Debug, Clone)]
pub enum Kind {
    Literal(u64, Type),
    Name(String),
    Buffer(Vec<Expr>),
    Let(String, Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    Print(String),
}
/// A parsed expression with read-only syntax and inferred type.
///
/// ```compile_fail
/// let defs = veyra::parse("fn f()->u32{0}").unwrap();
/// let forged = veyra::Expr((*defs[0].body).clone());
/// ```
///
/// ```compile_fail
/// let mut e = veyra::parse("fn f()->u32{0}").unwrap()[0].body.clone();
/// e.ty = Some(veyra::Type::Bool);
/// ```
#[derive(Debug, Clone)]
pub struct Expr(ExprView);

impl std::ops::Deref for Expr {
    type Target = ExprView;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Read-only through [`Expr`]. A standalone view cannot be converted back.
#[derive(Debug, Clone)]
pub struct ExprView {
    pub kind: Kind,
    pub token: Token,
    pub ty: Option<Type>,
}
impl Expr {
    fn new(kind: Kind, token: Token) -> Self {
        Self(ExprView {
            kind,
            token,
            ty: None,
        })
    }
}
/// A parser-produced declaration. Only the typechecker can annotate its body.
///
/// ```compile_fail
/// let defs = veyra::parse("fn f()->u32{0}").unwrap();
/// let forged = veyra::Definition((*defs[0]).clone());
/// ```
///
/// ```compile_fail
/// let mut d = veyra::parse("fn f()->u32{0}").unwrap().remove(0);
/// d.proof = true;
/// ```
#[derive(Debug, Clone)]
pub struct Definition(DefinitionView);

impl std::ops::Deref for Definition {
    type Target = DefinitionView;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Read-only through [`Definition`]. A standalone view cannot be converted back.
#[derive(Debug, Clone)]
pub struct DefinitionView {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub result: Type,
    pub body: Expr,
    pub proof: bool,
    pub token: Token,
}
struct Parser {
    tokens: Vec<Token>,
    i: usize,
}
impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.i]
    }
    fn pop(&mut self) -> Token {
        let t = self.peek().clone();
        if self.i + 1 < self.tokens.len() {
            self.i += 1;
        }
        t
    }
    fn accept(&mut self, s: &str) -> bool {
        if self.peek().text == s {
            self.pop();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, s: &str) -> Result<Token> {
        let t = self.pop();
        if t.text != s {
            Err(syntax(&t, format!("expected '{s}', got '{}'", t.text)))
        } else {
            Ok(t)
        }
    }
    fn name(&mut self) -> Result<Token> {
        let t = self.pop();
        if !t.text.as_bytes().first().is_some_and(|c| alpha(*c)) || reserved(&t.text) {
            Err(syntax(&t, "expected non-reserved identifier"))
        } else {
            Ok(t)
        }
    }
    fn depth(&self, n: usize) -> Result<()> {
        if n > 256 {
            Err(error(
                self.peek(),
                "source nesting limit exceeded",
                "Reduce expression/type nesting (maximum 256). No verification result was issued.",
            ))
        } else {
            Ok(())
        }
    }
    fn ty(&mut self, n: usize) -> Result<Type> {
        self.depth(n)?;
        let t = self.pop();
        match t.text.as_str() {
            "u8" => Ok(Type::U8),
            "u32" => Ok(Type::U32),
            "bool" => Ok(Type::Bool),
            "[" => {
                self.expect("u8")?;
                self.expect(";")?;
                let tok = self.pop();
                let n = tok
                    .text
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=256).contains(n))
                    .ok_or_else(|| syntax(&tok, "buffer length must be between 1 and 256"))?;
                self.expect("]")?;
                Ok(Type::Buffer(n))
            }
            "fn" => {
                self.expect("(")?;
                let mut p = vec![];
                if self.peek().text != ")" {
                    loop {
                        p.push(self.ty(n + 1)?);
                        if !self.accept(",") {
                            break;
                        }
                    }
                }
                self.expect(")")?;
                self.expect("->")?;
                Ok(Type::Fn(p, Box::new(self.ty(n + 1)?)))
            }
            _ => Err(error(
                &t,
                "expected type",
                "Use u8, u32, bool, [u8;N], or fn(T,...)->R. unit is only an output-main result.",
            )),
        }
    }
    fn block(&mut self, n: usize) -> Result<Expr> {
        self.depth(n)?;
        self.expect("{")?;
        let mut bindings = vec![];
        while self.accept("let") {
            let name = self.name()?;
            self.expect("=")?;
            let value = self.expr(0, n + 1)?;
            self.expect(";")?;
            bindings.push((name, value));
            if bindings.len() > 256 {
                return Err(syntax(self.peek(), "body exceeds 256 let bindings"));
            }
        }
        let mut body = self.expr(0, n + 1)?;
        self.expect("}")?;
        for (name, value) in bindings.into_iter().rev() {
            body = Expr::new(
                Kind::Let(name.text.clone(), Box::new(value), Box::new(body)),
                name,
            );
        }
        Ok(body)
    }
    fn precedence(s: &str) -> i32 {
        match s {
            "||" => 1,
            "&&" => 2,
            "==" | "!=" => 3,
            "<" | ">" | "<=" | ">=" => 4,
            "+" | "-" => 5,
            "*" | "/" | "%" => 6,
            _ => -1,
        }
    }
    fn expr(&mut self, min: i32, n: usize) -> Result<Expr> {
        self.depth(n)?;
        let t = self.pop();
        let kind = match t.text.as_str() {
            "print" => {
                self.expect("(")?;
                let s = self.pop();
                if !s.text.starts_with('"') {
                    return Err(syntax(&s, "print requires one string literal"));
                }
                let text = decode_string(&s)?;
                self.expect(")")?;
                Kind::Print(text)
            }
            "if" => {
                let c = self.expr(0, n + 1)?;
                let y = self.block(n + 1)?;
                self.expect("else")?;
                let no = self.block(n + 1)?;
                Kind::If(Box::new(c), Box::new(y), Box::new(no))
            }
            "!" => Kind::Not(Box::new(self.expr(7, n + 1)?)),
            "(" => {
                let e = self.expr(0, n + 1)?;
                self.expect(")")?;
                return self.tail(e, min, n);
            }
            "[" => {
                let mut values = vec![self.expr(0, n + 1)?];
                while self.accept(",") {
                    values.push(self.expr(0, n + 1)?);
                }
                self.expect("]")?;
                Kind::Buffer(values)
            }
            "true" | "false" => Kind::Literal(u64::from(t.text == "true"), Type::Bool),
            s if s.as_bytes()[0].is_ascii_digit() => {
                let (digits, ty) = if let Some(v) = s.strip_suffix("u8") {
                    (v, Type::U8)
                } else {
                    (s.strip_suffix("u32").unwrap_or(s), Type::U32)
                };
                let number=digits.parse::<u64>().ok().filter(|v|*v<=if ty==Type::U8{255}else{u32::MAX as u64}).ok_or_else(||error(&t,format!("literal out of range for {ty}"),"Use a representable literal. Arithmetic wraps, but out-of-range literals are errors."))?;
                Kind::Literal(number, ty)
            }
            s if alpha(s.as_bytes()[0]) && (!reserved(s) || s == "get") => Kind::Name(s.into()),
            _ => return Err(syntax(&t, "expected expression")),
        };
        self.tail(Expr::new(kind, t), min, n)
    }
    fn tail(&mut self, mut e: Expr, min: i32, n: usize) -> Result<Expr> {
        let mut count = 0;
        loop {
            let next = self.peek();
            let call = next.text == "(";
            let p = Self::precedence(&next.text);
            if !call && p < min {
                break;
            }
            if count == 256 {
                return Err(syntax(next, "expression chain exceeds 256 operations"));
            }
            count += 1;
            let op = self.pop();
            if call {
                let mut args = vec![];
                if self.peek().text != ")" {
                    loop {
                        args.push(self.expr(0, n + 1)?);
                        if !self.accept(",") {
                            break;
                        }
                    }
                }
                self.expect(")")?;
                let t = e.token.clone();
                e = Expr::new(Kind::Call(Box::new(e), args), t);
                continue;
            }
            let right = self.expr(p + 1, n + 1)?;
            e = Expr::new(
                Kind::Binary(op.text.clone(), Box::new(e), Box::new(right)),
                op,
            );
        }
        Ok(e)
    }
    fn program(&mut self) -> Result<Vec<Definition>> {
        let mut defs = vec![];
        while self.peek().text != "<eof>" {
            let k = self.pop();
            if k.text != "fn" && k.text != "proof" {
                return Err(syntax(&k, "expected fn or proof"));
            }
            let name = self.name()?;
            self.expect("(")?;
            let mut params = vec![];
            if self.peek().text != ")" {
                loop {
                    let p = self.name()?;
                    self.expect(":")?;
                    params.push((p.text, self.ty(0)?));
                    if !self.accept(",") {
                        break;
                    }
                }
            }
            self.expect(")")?;
            let result = if k.text == "proof" {
                Type::Bool
            } else {
                self.expect("->")?;
                if self.accept("unit") {
                    Type::Unit
                } else {
                    self.ty(0)?
                }
            };
            let body = self.block(0)?;
            defs.push(Definition(DefinitionView {
                name: name.text.clone(),
                params,
                result,
                body,
                proof: k.text == "proof",
                token: name,
            }));
        }
        Ok(defs)
    }
}
pub fn parse(source: &str) -> Result<Vec<Definition>> {
    Parser {
        tokens: lex(source)?,
        i: 0,
    }
    .program()
}
fn require(actual: &Type, expected: &Type, t: &Token) -> Result<()> {
    if actual == expected {
        Ok(())
    } else {
        Err(error(t,format!("expected {expected}, got {actual}"),"Use matching explicit types; unsuffixed integers are u32. No implicit numeric conversions exist."))
    }
}
type Types = BTreeMap<String, Type>;
// Each Visit leaves one type on the value stack. Schedule checks in reverse
// order so errors and annotations follow the same left-to-right traversal.
fn infer(root: &mut Expr, env: &mut Types) -> Result<Type> {
    enum Task<'a> {
        Visit(&'a mut Expr, usize),
        Annotate(&'a mut Option<Type>),
        Expect(Type, Token),
        Bind(&'a str),
        Unbind(&'a str),
        Branches(Token),
        Binary(&'a str, &'a Token),
        Call(&'a mut [Expr], &'a Token, usize),
        CheckBuffer(&'a Token),
        Yield(Type),
    }
    use Task::*;
    let mut work = vec![Visit(root, 0)];
    let mut values: Vec<Type> = Vec::new();
    while let Some(task) = work.pop() {
        match task {
            Visit(expr, depth) => {
                let ExprView { token: t, kind, ty } = &mut expr.0;
                if depth > 768 {
                    return Err(syntax(
                        t,
                        "typechecking depth limit exceeded; no verification result",
                    ));
                }
                work.push(Annotate(ty));
                let next = depth + 1;
                match kind {
                    Kind::Print(_) => {
                        return Err(error(
                            t,
                            "print is forbidden in pure functions and proofs",
                            "Only fn main() -> unit { print(\"literal\") } can output; it is not callable.",
                        ));
                    }
                    Kind::Literal(_, ty) => values.push(ty.clone()),
                    Kind::Name(name) => {
                        let ty = env.get(name).ok_or_else(|| {
                            error(
                                t,
                                format!("unknown name '{name}'"),
                                "Use an earlier pure function or a local binding. \
                                 Recursion, forward references, and calling output main or proof names are unsupported.",
                            )
                        })?;
                        values.push(ty.clone());
                    }
                    Kind::Buffer(items) => {
                        if items.len() > 256 {
                            return Err(syntax(t, "buffer length exceeds 256"));
                        }
                        work.push(Yield(Type::Buffer(items.len())));
                        for item in items.iter_mut().rev() {
                            work.push(Expect(Type::U8, item.token.clone()));
                            work.push(Visit(item, next));
                        }
                    }
                    Kind::Let(name, val, body) => {
                        if env.contains_key(name) {
                            return Err(syntax(t, format!("duplicate or shadowed name '{name}'")));
                        }
                        work.push(Unbind(name));
                        work.push(Visit(body, next));
                        work.push(Bind(name));
                        work.push(Visit(val, next));
                    }
                    Kind::If(c, y, n) => {
                        work.push(Branches(n.token.clone()));
                        work.push(Visit(n, next));
                        work.push(Visit(y, next));
                        work.push(Expect(Type::Bool, c.token.clone()));
                        work.push(Visit(c, next));
                    }
                    Kind::Not(v) => {
                        work.push(Yield(Type::Bool));
                        work.push(Expect(Type::Bool, t.clone()));
                        work.push(Visit(v, next));
                    }
                    Kind::Binary(op, l, r) => {
                        work.push(Binary(op, t));
                        work.push(Visit(r, next));
                        work.push(Visit(l, next));
                    }
                    Kind::Call(f, args) => {
                        if matches!(&f.kind, Kind::Name(name) if name == "get") {
                            let [buffer, index] = args.as_mut_slice() else {
                                return Err(syntax(t, "get expects a buffer and a u32 index"));
                            };
                            work.push(Yield(Type::U8));
                            work.push(Expect(Type::U32, index.token.clone()));
                            work.push(Visit(index, next));
                            work.push(CheckBuffer(t));
                            work.push(Visit(buffer, next));
                        } else {
                            work.push(Call(args, t, next));
                            work.push(Visit(f, next));
                        }
                    }
                }
            }
            Annotate(slot) => *slot = values.last().cloned(),
            Yield(ty) => values.push(ty),
            Expect(expected, t) => require(&values.pop().unwrap(), &expected, &t)?,
            Bind(name) => {
                env.insert(name.to_owned(), values.pop().unwrap());
            }
            Unbind(name) => {
                env.remove(name);
            }
            Branches(t) => {
                let other = values.pop().unwrap();
                require(&other, values.last().unwrap(), &t)?;
            }
            Binary(op, t) => {
                let rt = values.pop().unwrap();
                let lt = values.pop().unwrap();
                require(&rt, &lt, t)?;
                match op {
                    "&&" | "||" => require(&lt, &Type::Bool, t)?,
                    "==" | "!=" => {
                        if !lt.numeric() && lt != Type::Bool {
                            return Err(syntax(t, "equality requires scalar operands"));
                        }
                    }
                    _ => {
                        if !lt.numeric() {
                            return Err(syntax(
                                t,
                                "arithmetic and ordering require unsigned integers",
                            ));
                        }
                    }
                }
                values.push(if matches!(op, "+" | "-" | "*" | "/" | "%") {
                    lt
                } else {
                    Type::Bool
                });
            }
            CheckBuffer(t) => {
                if !matches!(values.pop().unwrap(), Type::Buffer(_)) {
                    return Err(syntax(t, "get expects a byte buffer"));
                }
            }
            Call(args, t, depth) => {
                let Type::Fn(params, result) = values.pop().unwrap() else {
                    return Err(syntax(t, "attempted to call a non-function"));
                };
                if params.len() != args.len() {
                    return Err(error(
                        t,
                        "wrong number of arguments",
                        format!(
                            "Expected {} arguments; supply one value of each declared parameter type.",
                            params.len()
                        ),
                    ));
                }
                work.push(Yield(*result));
                for (arg, expected) in args.iter_mut().zip(params).rev() {
                    work.push(Expect(expected, arg.token.clone()));
                    work.push(Visit(arg, depth));
                }
            }
        }
    }
    debug_assert_eq!(values.len(), 1);
    Ok(values.pop().unwrap())
}
pub fn typecheck(defs: &mut [Definition]) -> Result<()> {
    let mut env = Types::new();
    let mut names = BTreeSet::new();
    for d in defs {
        let d = &mut d.0;
        if !names.insert(d.name.clone()) {
            return Err(syntax(
                &d.token,
                format!("duplicate definition '{}'", d.name),
            ));
        }
        let mut local = env.clone();
        for (name, ty) in &d.params {
            if local.insert(name.clone(), ty.clone()).is_some() {
                return Err(syntax(
                    &d.token,
                    format!("duplicate or shadowed parameter '{name}'"),
                ));
            }
        }
        if d.result == Type::Unit {
            if d.name != "main" || !d.params.is_empty() || !matches!(d.body.kind, Kind::Print(_)) {
                return Err(syntax(
                    &d.token,
                    "unit is reserved for fn main() -> unit { print(\"literal\") }",
                ));
            }
            d.body.0.ty = Some(Type::Unit);
            continue;
        }
        require(&infer(&mut d.body, &mut local)?, &d.result, &d.body.token)?;
        if d.proof {
            let mut cases = 1;
            for (_, ty) in &d.params {
                cases*=match ty{Type::Bool=>2,Type::U8=>256,_=>return Err(error(&d.token,"proof binders require complete bool and u8 domains","No sampled or truncated domains are accepted. u32, buffers and functions cannot be quantified."))};
                if cases > MAX_CASES {
                    return Err(error(&d.token,"proof exceeds 65536 cases; no verification performed","Reduce quantified parameters or split independent claims. Replacing universal claims with samples changes their meaning."));
                }
            }
        } else {
            env.insert(
                d.name.clone(),
                Type::Fn(
                    d.params.iter().map(|p| p.1.clone()).collect(),
                    Box::new(d.result.clone()),
                ),
            );
        }
    }
    Ok(())
}
#[derive(Clone, Debug)]
pub enum Value {
    Scalar(u64),
    Buffer(Vec<u8>),
    Function(usize),
}
impl Value {
    fn number(&self) -> u64 {
        if let Self::Scalar(n) = self {
            *n
        } else {
            unreachable!("typed scalar")
        }
    }
}
pub type Values = BTreeMap<String, Value>;
/// Low-level evaluation requires a typed expression, its matching definitions
/// and well-typed bindings. It produces no verification evidence. Use
/// [`Program::reference_output`] to evaluate a loaded entry.
pub struct Evaluator<'a> {
    defs: &'a [Definition],
    globals: Values,
    pub steps: u64,
    pub limit: u64,
}
impl<'a> Evaluator<'a> {
    pub fn new(defs: &'a [Definition]) -> Self {
        let globals = defs
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.proof && d.result != Type::Unit)
            .map(|(i, d)| (d.name.clone(), Value::Function(i)))
            .collect();
        Self {
            defs,
            globals,
            steps: 0,
            limit: MAX_STEPS,
        }
    }
    fn visit(&mut self, e: &Expr, depth: usize) -> Result<()> {
        self.steps += 1;
        if self.steps > self.limit {
            return Err(error(
                &e.token,
                "evaluation budget exhausted; no verification result",
                "Simplify the computation. Exhaustion is an error, never a successful proof.",
            ));
        }
        if depth > 768 {
            return Err(syntax(
                &e.token,
                "evaluation nesting limit exceeded; no verification result",
            ));
        }
        Ok(())
    }

    pub fn eval(&mut self, e: &Expr, env: &Values, depth: usize) -> Result<Value> {
        #[cfg(test)]
        if depth == 0 {
            o4::observe(env, self.steps);
        }
        self.visit(e, depth)?;
        let t = &e.token;
        Ok(match &e.kind {
            Kind::Print(_) => {
                return Err(error(
                    t,
                    "output cannot be evaluated by the pure verifier",
                    "Use a hosted entry point for output; proofs must remain pure.",
                ))
            }
            Kind::Literal(n, _) => Value::Scalar(*n),
            Kind::Name(name) => env
                .get(name)
                .or_else(|| self.globals.get(name))
                .expect("typechecked name")
                .clone(),
            Kind::Buffer(items) => {
                let mut values = vec![];
                for x in items {
                    values.push(self.eval(x, env, depth + 1)?.number() as u8);
                }
                Value::Buffer(values)
            }
            Kind::Let(name, val, body) => {
                let v = self.eval(val, env, depth + 1)?;
                let mut local = env.clone();
                local.insert(name.clone(), v);
                self.eval(body, &local, depth + 1)?
            }
            Kind::If(c, y, n) => {
                let yes = self.eval(c, env, depth + 1)?.number() != 0;
                self.eval(if yes { y } else { n }, env, depth + 1)?
            }
            Kind::Not(x) => Value::Scalar(u64::from(self.eval(x, env, depth + 1)?.number() == 0)),
            Kind::Binary(op, left, right) => {
                // Visit the left chain in preorder, then apply its operators inside out.
                // Keep the already charged outer operation off the heap for simple pairs.
                let outer = (e, op.as_str(), right.as_ref(), depth + 1);
                let mut pending = Vec::new();
                let mut operand = left.as_ref();
                let mut level = depth + 1;
                while let Kind::Binary(op, left, right) = &operand.kind {
                    self.visit(operand, level)?;
                    level += 1;
                    pending.push((operand, op.as_str(), right.as_ref(), level));
                    operand = left;
                }
                let mut l = self.eval(operand, env, level)?.number();
                for (e, op, r, level) in pending.into_iter().rev().chain([outer]) {
                    if (op == "&&" && l == 0) || (op == "||" && l != 0) {
                        l = u64::from(l != 0);
                        continue;
                    }
                    let r = self.eval(r, env, level)?.number();
                    if matches!(op, "/" | "%") && r == 0 {
                        return Err(error(
                            &e.token,
                            "division by zero",
                            "Guard division/remainder with a nonzero divisor condition.",
                        ));
                    }
                    let mut v = match op {
                        "+" => l.wrapping_add(r),
                        "-" => l.wrapping_sub(r),
                        "*" => l.wrapping_mul(r),
                        "/" => l / r,
                        "%" => l % r,
                        "==" => u64::from(l == r),
                        "!=" => u64::from(l != r),
                        "<" => u64::from(l < r),
                        ">" => u64::from(l > r),
                        "<=" => u64::from(l <= r),
                        ">=" => u64::from(l >= r),
                        "&&" => u64::from(l != 0 && r != 0),
                        "||" => u64::from(l != 0 || r != 0),
                        _ => unreachable!(),
                    };
                    if e.ty == Some(Type::U8) {
                        v &= 255;
                    } else if e.ty == Some(Type::U32) {
                        v &= u32::MAX as u64;
                    }
                    l = v;
                }
                Value::Scalar(l)
            }
            Kind::Call(f, args) => {
                if matches!(&f.kind,Kind::Name(n) if n=="get") {
                    let Value::Buffer(b) = self.eval(&args[0], env, depth + 1)? else {
                        unreachable!()
                    };
                    let i = self.eval(&args[1], env, depth + 1)?.number() as usize;
                    let v = *b.get(i).ok_or_else(|| {
                        error(
                            t,
                            format!("buffer index {i} out of bounds (length {})", b.len()),
                            "Require index < buffer length; indexing does not wrap.",
                        )
                    })?;
                    Value::Scalar(v as u64)
                } else {
                    let Value::Function(index) = self.eval(f, env, depth + 1)? else {
                        unreachable!()
                    };
                    let d = &self.defs[index];
                    let mut local = Values::new();
                    for ((name, _), arg) in d.params.iter().zip(args) {
                        local.insert(name.clone(), self.eval(arg, env, depth + 1)?);
                    }
                    self.eval(&d.body, &local, depth + 1)?
                }
            }
        })
    }
}
/// A snapshot produced only by `Program::load` after typechecking and verification.
/// Existing field reads work through shared dereferencing.
///
/// ```
/// use veyra::{Program, backend::{emit, Mode}};
/// let p = Program::load("fn main()->u32{42} proof ok(){main()==42}").unwrap();
/// assert_eq!(p.defs.len(), 2);
/// assert_eq!(p.reports.len(), 1);
/// assert_eq!(p.reference_output().unwrap(), b"42\n");
/// assert!(emit(&p, Mode::Hosted).is_ok());
/// ```
///
/// ```compile_fail
/// let mut p = veyra::Program::load("fn main()->u32{1}").unwrap();
/// p.defs.clear();
/// ```
///
/// ```compile_fail
/// let view = veyra::ProgramView { defs: vec![], reports: vec![] };
/// let forged = veyra::Program(view);
/// ```
///
/// ```compile_fail
/// let mut p = veyra::Program::load("proof p(){true}").unwrap();
/// p.reports.clear();
/// ```
#[derive(Debug)]
pub struct Program(ProgramView);

impl std::ops::Deref for Program {
    type Target = ProgramView;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Read-only through [`Program`]. A standalone view cannot be converted back.
#[derive(Debug)]
pub struct ProgramView {
    pub defs: Vec<Definition>,
    pub reports: Vec<String>,
}
/// The last frontend transition attempted before reporting an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrontendPhase {
    Parse,
    Type,
    Proof,
}

impl Program {
    pub fn load(source: &str) -> Result<Self> {
        Self::load_with_diagnostics(source, |_, e, _| e)
    }

    /// Render against the original tree before dropping it on failure.
    /// Parse failures have no tree. Type failures can have partial annotations.
    pub fn load_with_diagnostics<E>(
        source: &str,
        render: impl FnOnce(FrontendPhase, Diagnostic, &[Definition]) -> E,
    ) -> std::result::Result<Self, E> {
        let mut defs = match parse(source) {
            Ok(defs) => defs,
            Err(e) => return Err(render(FrontendPhase::Parse, e, &[])),
        };
        if let Err(e) = typecheck(&mut defs) {
            return Err(render(FrontendPhase::Type, e, &defs));
        }
        let reports = verify_typed(&defs, MAX_STEPS)
            .map_err(|e| render(FrontendPhase::Proof, e, &defs))?;
        Ok(Self(ProgramView { defs, reports }))
    }
    pub fn entry(&self) -> Result<&Definition> {
        self.defs
            .iter()
            .find(|d| {
                !d.proof
                    && d.name == "main"
                    && d.params.is_empty()
                    && matches!(d.result, Type::U32 | Type::Unit)
            })
            .ok_or_else(|| {
                error(
                    &Token {
                        line: 1,
                        column: 1,
                        ..Token::default()
                    },
                    "build/run requires fn main() -> u32 or fn main() -> unit",
                    "Library objects can omit main; hosted executables need an entry point.",
                )
            })
    }
    pub fn reference_output(&self) -> Result<Vec<u8>> {
        let main = self.entry()?;
        if let Kind::Print(text) = &main.body.kind {
            return Ok(text.as_bytes().to_vec());
        }
        let mut ev = Evaluator::new(&self.defs);
        let v = ev.eval(&main.body, &Values::new(), 0)?.number();
        Ok(format!("{v}\n").into_bytes())
    }
}
/// Check the supplied declarations as a unit, then verify with a per-case budget.
/// Reports describe only this slice and cannot be used to authorize emission.
pub fn verify(defs: &[Definition], limit: u64) -> Result<Vec<String>> {
    // Even immutable declarations can be reordered or combined across files.
    // Recompute all annotations and binder restrictions in this exact context.
    let mut checked = defs.to_vec();
    typecheck(&mut checked)?;
    verify_typed(&checked, limit)
}

// Only called immediately after successful whole-slice typechecking.
fn verify_typed(defs: &[Definition], limit: u64) -> Result<Vec<String>> {
    let mut ev = Evaluator::new(defs);
    ev.limit = limit;
    let mut reports = vec![];
    fn visit(
        d: &Definition,
        index: usize,
        env: &mut Values,
        ev: &mut Evaluator<'_>,
        count: &mut u64,
    ) -> Result<()> {
        if let Some((name, ty)) = d.params.get(index) {
            let n = if *ty == Type::Bool { 2 } else { 256 };
            for v in 0..n {
                env.insert(name.clone(), Value::Scalar(v));
                visit(d, index + 1, env, ev, count)?;
            }
            return Ok(());
        }
        let bindings = d
            .params
            .iter()
            .map(|(name, ty)| {
                let n = env[name].number();
                format!(
                    "{name}={}",
                    if *ty == Type::Bool {
                        (n != 0).to_string()
                    } else {
                        n.to_string()
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        ev.steps = 0;
        let result = ev.eval(&d.body, env, 0).map_err(|mut e| {
            e.message = format!("proof '{}' failed at {{{bindings}}}: {}", d.name, e.message);
            e
        })?;
        if result.number() == 0 {
            return Err(error(&d.token,format!("proof '{}' false; counterexample {{{bindings}}}",d.name),"Correct the function or proposition. No output is emitted while any declared proof fails."));
        }
        *count += 1;
        Ok(())
    }
    for d in defs.iter().filter(|d| d.proof) {
        let mut count = 0;
        visit(d, 0, &mut Values::new(), &mut ev, &mut count)?;
        reports.push(format!(
            "verified {}: exhaustive finite proof, {count} cases; no user axioms",
            d.name
        ));
    }
    Ok(reports)
}
pub mod backend;

#[cfg(test)]
mod o1;

#[cfg(test)]
mod o4;

/// An entire parser result. A caller cannot splice unrelated trees into it.
pub struct ParsedUnit(Vec<Definition>);

/// Annotation is complete, but no proposition has been verified yet.
pub struct TypedUnit(Vec<Definition>);

impl ParsedUnit {
    pub fn new(source: &str) -> Result<Self> {
        parse(source).map(Self)
    }

    pub fn definitions(&self) -> &[Definition] {
        &self.0
    }

    pub fn annotate(mut self) -> Result<TypedUnit> {
        typecheck(&mut self.0)?;
        Ok(TypedUnit(self.0))
    }
}

impl TypedUnit {
    pub fn definitions(&self) -> &[Definition] {
        &self.0
    }

    pub fn verify(self) -> Result<Program> {
        let reports = verify_typed(&self.0, MAX_STEPS)?;
        Ok(Program(ProgramView { defs: self.0, reports }))
    }
}
