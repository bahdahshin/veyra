//! LL(1) table derived from the published EBNF. Independent of the
//! compiler's token cursor, precedence table and recursive descent.
use std::collections::{BTreeMap, BTreeSet};

type Rules = BTreeMap<String, Vec<Vec<String>>>;
type Set = BTreeSet<String>;
type Sets = BTreeMap<String, Set>;
const EMPTY: &str = "";
const END: &str = "$";

// Only the notation used in the syntax section. Keep quoted terminals
// intact so '(' and '||' cannot be confused with EBNF metacharacters.
fn symbols(mut s: &str) -> Vec<&str> {
    let mut tokens = vec![];
    while !s.is_empty() {
        s = s.trim_start();
        if s.is_empty() {
            break;
        }
        let n = if let Some(rest) = s.strip_prefix('\'') {
            rest.find('\'').unwrap() + 2
        } else if s.starts_with(['(', ')', '?', '*', '|']) {
            1
        } else {
            s.find(|c: char| !c.is_ascii_alphabetic())
                .unwrap_or(s.len())
        };
        assert!(n > 0, "unsupported EBNF at {s}");
        tokens.push(&s[..n]);
        s = &s[n..];
    }
    tokens
}

// Synthetic rules disappear when building the concrete syntax tree.
fn lower(input: &mut &[&str], rules: &mut Rules) -> Vec<Vec<String>> {
    let mut alts = vec![vec![]];
    while let Some((&part, rest)) = input.split_first() {
        if part == ")" {
            break;
        }
        *input = rest;
        if part == "|" {
            alts.push(vec![]);
            continue;
        }
        let item = match part {
            "(" => {
                let group = lower(input, rules);
                assert_eq!(input.first(), Some(&")"));
                *input = &input[1..];
                let key = format!("#{}", rules.len());
                rules.insert(key.clone(), group);
                key
            }
            "?" | "*" => {
                let prev = alts.last_mut().unwrap().pop().unwrap();
                let key = format!("#{}", rules.len());
                let mut body = vec![prev];
                if part == "*" {
                    body.push(key.clone());
                }
                rules.insert(key.clone(), vec![body, vec![]]);
                key
            }
            _ => part.to_owned(),
        };
        alts.last_mut().unwrap().push(item);
    }
    alts
}

fn grammar() -> Rules {
    let text = include_str!("../../grammar/program.ebnf");
    let mut productions = Vec::<String>::new();
    for line in text.lines().map(str::trim).filter(|s| !s.is_empty()) {
        if line.starts_with('|') {
            productions.last_mut().unwrap().push_str(line);
        } else {
            productions.push(line.to_owned());
        }
    }
    let mut rules = Rules::new();
    for line in productions {
        let (name, rhs) = line.split_once("::=").unwrap();
        let tokens = symbols(rhs);
        let mut input = tokens.as_slice();
        let alts = lower(&mut input, &mut rules);
        assert!(input.is_empty());
        assert!(rules.insert(name.trim().to_owned(), alts).is_none());
    }
    // Unsuffixed decimals are both legal expressions and type lengths.
    rules.insert(
        "integer".into(),
        vec![vec!["decimal".into()], vec!["suffixed".into()]],
    );
    rules
}

fn first_of(seq: &[String], first: &Sets) -> Set {
    let mut set = Set::new();
    for name in seq {
        let Some(starts) = first.get(name) else {
            assert!(
                name.starts_with('\'')
                    || matches!(
                        name.as_str(),
                        "EOF" | "decimal" | "suffixed" | "string" | "id"
                    ),
                "undefined {name}"
            );
            set.insert(name.clone());
            return set;
        };
        set.extend(starts.iter().filter(|s| !s.is_empty()).cloned());
        if !starts.contains(EMPTY) {
            return set;
        }
    }
    set.insert(EMPTY.into());
    set
}

pub struct Table {
    rows: BTreeMap<String, BTreeMap<String, usize>>,
    bodies: Vec<Vec<String>>,
    pub terminals: Set,
}

pub struct Node<'a> {
    pub name: &'a str,
    pub text: &'a str,
    pub children: Vec<Node<'a>>,
}

impl Table {
    pub fn build() -> Self {
        Self::compile(grammar())
    }

    fn compile(rules: Rules) -> Self {
        let mut first: Sets = rules.keys().map(|k| (k.clone(), Set::new())).collect();
        let mut follow = first.clone();
        follow.get_mut("program").unwrap().insert(END.into());
        // Least fixed point: each pass only adds members of a finite set.
        loop {
            let before = (first.clone(), follow.clone());
            for (name, alts) in &rules {
                for body in alts {
                    let starts = first_of(body, &first);
                    first.get_mut(name).unwrap().extend(starts);
                    for (i, symbol) in body.iter().enumerate() {
                        if rules.contains_key(symbol) {
                            let mut next = first_of(&body[i + 1..], &first);
                            if next.remove(EMPTY) {
                                next.extend(follow[name].iter().cloned());
                            }
                            follow.get_mut(symbol).unwrap().extend(next);
                        }
                    }
                }
            }
            if first == before.0 && follow == before.1 {
                break;
            }
        }
        // Before consuming a terminal, expansion can descend through
        // nullable prefixes. Topologically eliminate those dependencies.
        let mut done = Set::new();
        while done.len() < rules.len() {
            let before = done.len();
            for (name, alts) in &rules {
                if alts.iter().all(|body| {
                    for symbol in body {
                        if !rules.contains_key(symbol) {
                            break;
                        }
                        if !done.contains(symbol) {
                            return false;
                        }
                        if !first[symbol].contains(EMPTY) {
                            break;
                        }
                    }
                    true
                }) {
                    done.insert(name.clone());
                }
            }
            assert!(
                done.len() > before,
                "grammar can recurse without consuming input"
            );
        }
        let mut table = Self {
            rows: BTreeMap::new(),
            bodies: vec![],
            terminals: Set::new(),
        };
        for (name, alts) in &rules {
            let row = table.rows.entry(name.clone()).or_default();
            for body in alts {
                let mut predict = first_of(body, &first);
                if predict.remove(EMPTY) {
                    predict.extend(follow[name].iter().cloned());
                }
                assert!(!predict.is_empty(), "empty prediction for {name}");
                for look in predict {
                    assert!(
                        row.insert(look.clone(), table.bodies.len()).is_none(),
                        "LL(1) conflict on {name} with {look}"
                    );
                }
                table
                    .terminals
                    .extend(body.iter().filter(|s| !rules.contains_key(*s)).cloned());
                table.bodies.push(body.clone());
            }
        }
        table
    }

    pub fn production_count(&self) -> usize {
        self.bodies.len()
    }

    // Input contains preclassified (terminal, spelling) pairs. Recursion
    // follows EBNF productions, never the compiler's precedence thresholds.
    pub fn parse<'a>(
        &'a self,
        tokens: &[(&str, &'a str)],
        used: &mut BTreeSet<usize>,
    ) -> Option<Node<'a>> {
        let mut rest = tokens;
        let mut roots = vec![];
        self.expand("program", &mut rest, &mut roots, used)?;
        assert!(rest.is_empty());
        Some(roots.pop().unwrap())
    }

    fn expand<'a>(
        &'a self,
        name: &'a str,
        rest: &mut &[(&str, &'a str)],
        out: &mut Vec<Node<'a>>,
        used: &mut BTreeSet<usize>,
    ) -> Option<()> {
        if let Some(row) = self.rows.get(name) {
            let look = rest.first().map_or(END, |t| t.0);
            let &id = row.get(look)?;
            used.insert(id);
            let mut children = vec![];
            let dest = if name.starts_with('#') {
                &mut *out
            } else {
                &mut children
            };
            for symbol in &self.bodies[id] {
                self.expand(symbol, rest, dest, used)?;
            }
            if !name.starts_with('#') {
                out.push(Node {
                    name,
                    text: "",
                    children,
                });
            }
        } else {
            let (&(kind, text), suffix) = rest.split_first()?;
            if kind != name {
                return None;
            }
            *rest = suffix;
            out.push(Node {
                name,
                text,
                children: vec![],
            });
        }
        Some(())
    }
}

#[test]
#[should_panic(expected = "LL(1) conflict")]
fn rejects_nullable_follow_conflict() {
    // Both alternatives can start on EOF in this context.
    let mut rules = grammar();
    rules.get_mut("program").unwrap()[0].insert(1, "opt".into());
    rules.insert("opt".into(), vec![vec![], vec!["EOF".into()]]);
    Table::compile(rules);
}

#[test]
#[should_panic(expected = "recurse without consuming input")]
fn rejects_cycle_through_nullable_prefix() {
    let mut rules = grammar();
    rules.insert("opt".into(), vec![vec![]]);
    rules
        .get_mut("program")
        .unwrap()
        .push(vec!["opt".into(), "program".into()]);
    Table::compile(rules);
}

#[test]
fn published_grammar_files_match_the_reference() {
    let doc = include_str!("../../docs/grammar.md").replace("\r\n", "\n");
    let blocks: Vec<_> = doc
        .split("```text\n")
        .skip(1)
        .take(4)
        .map(|s| s.split_once("```").unwrap().0)
        .collect();
    assert_eq!(
        include_str!("../../grammar/lexical.ebnf").replace("\r\n", "\n"),
        blocks[..3].concat()
    );
    assert_eq!(
        include_str!("../../grammar/program.ebnf").replace("\r\n", "\n"),
        blocks[3]
    );
}
