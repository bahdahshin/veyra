//! A phase validator over the public compiler API. No emission authority
//! is constructed here. Only Program::load can provide a verified Program.
use std::collections::{BTreeMap, BTreeSet};
use veyra::{parse, typecheck, Definition, Expr, Kind, Program, Type};

type Result<T> = std::result::Result<T, String>;
type Site = (usize, usize);
type Links = BTreeMap<Site, Binding>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    Global(usize),
    Parameter(usize, usize),
    Local(Site),
    Get,
}

pub struct Parsed<'a> {
    source: &'a str,
    defs: Vec<Definition>,
}
pub struct Resolved<'a> {
    parsed: Parsed<'a>,
    links: Links,
}
pub struct Typed<'a>(Resolved<'a>);

impl<'a> Parsed<'a> {
    pub fn new(source: &'a str) -> Result<Self> {
        let defs = parse(source).map_err(|e| e.to_string())?;
        Ok(Self { source, defs })
    }

    pub fn resolve(self) -> Result<Resolved<'a>> {
        let links = inspect(&self.defs, false)?;
        Ok(Resolved {
            parsed: self,
            links,
        })
    }
}

impl<'a> Resolved<'a> {
    pub fn links(&self) -> &Links {
        &self.links
    }
    pub fn annotate(mut self) -> Result<Typed<'a>> {
        typecheck(&mut self.parsed.defs).map_err(|e| e.to_string())?;
        if inspect(&self.parsed.defs, true)? != self.links {
            return Err("typechecking changed name resolution".into());
        }
        Ok(Typed(self))
    }
}

impl Typed<'_> {
    pub fn verify(self) -> Result<Program> {
        let program = Program::load(self.0.parsed.source).map_err(|e| e.to_string())?;
        if inspect(&program.defs, true)? != self.0.links {
            return Err("verification changed name resolution".into());
        }
        if program.reports.len() != program.defs.iter().filter(|d| d.proof).count() {
            return Err("proof/report count mismatch".into());
        }
        Ok(program)
    }
}

// The explicit work stack handles long left-associated chains.
enum Job<'a> {
    Visit(&'a Expr),
    Bind(&'a str, Site),
    Unbind(&'a str),
}

fn inspect(defs: &[Definition], typed: bool) -> Result<Links> {
    use Job::*;
    let mut links = Links::new();
    let mut published = BTreeMap::new();
    let mut names = BTreeSet::new();
    for (i, d) in defs.iter().enumerate() {
        if !names.insert(d.name.as_str()) {
            return Err(format!("duplicate {}", d.name));
        }
        let mut env = published.clone();
        for (j, (name, _)) in d.params.iter().enumerate() {
            if env
                .insert(name.as_str(), Binding::Parameter(i, j))
                .is_some()
            {
                return Err(format!("parameter collision {name}"));
            }
        }
        if typed && d.body.ty.as_ref() != Some(&d.result) {
            return Err("result annotation mismatch".into());
        }
        let mut jobs = vec![Visit(&d.body)];
        while let Some(job) = jobs.pop() {
            let e = match job {
                Visit(e) => e,
                Bind(n, at) => {
                    if env.insert(n, Binding::Local(at)).is_some() {
                        return Err(format!("shadow {n}"));
                    }
                    continue;
                }
                Unbind(n) => {
                    env.remove(n);
                    continue;
                }
            };
            let site = (e.token.line, e.token.column);
            if e.ty.is_some() != typed {
                return Err(format!("bad annotation at {site:?}"));
            }
            match &e.kind {
                Kind::Name(n) => {
                    let binding = env
                        .get(n.as_str())
                        .ok_or_else(|| format!("unresolved {n} at {site:?}"))?;
                    links.insert(site, *binding);
                }
                Kind::Literal(..) | Kind::Print(_) => {}
                Kind::Buffer(items) => jobs.extend(items.iter().rev().map(Visit)),
                Kind::Let(n, rhs, body) => {
                    jobs.extend([Unbind(n), Visit(body), Bind(n, site), Visit(rhs)])
                }
                Kind::If(c, y, n) => jobs.extend([Visit(n), Visit(y), Visit(c)]),
                Kind::Not(x) => jobs.push(Visit(x)),
                Kind::Binary(_, a, b) => jobs.extend([Visit(b), Visit(a)]),
                Kind::Call(f, args) => {
                    jobs.extend(args.iter().rev().map(Visit));
                    if matches!(&f.kind,Kind::Name(name) if name=="get") {
                        if f.ty.is_some() {
                            return Err("intrinsic must not be a function value".into());
                        }
                        links.insert((f.token.line, f.token.column), Binding::Get);
                    } else {
                        jobs.push(Visit(f));
                    }
                }
            }
        }
        if !d.proof && d.result != Type::Unit {
            published.insert(d.name.as_str(), Binding::Global(i));
        }
    }
    Ok(links)
}
