use std::collections::{BTreeMap, BTreeSet};
fn audit(rows: &str) -> Result<usize, &'static str> {
    let mut ids = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut issues = BTreeMap::<_, BTreeSet<_>>::new();
    for line in rows.lines() {
        let fields = line.split_whitespace().collect::<Vec<_>>();
        let &[id, task, round, score, issue] = fields.as_slice() else {
            return Err("fields");
        };
        if !matches!(task, "predict" | "edit" | "repair")
            || !matches!(round, "before" | "after")
            || !matches!(score, "pass" | "fail")
        {
            return Err("value");
        }
        if !seen.insert((id, task, round)) {
            return Err("duplicate");
        }
        ids.insert(id);
        if round == "before" && issue != "-" {
            issues.entry((task, issue)).or_default().insert(id);
        }
    }
    if ids.len() < 3 {
        return Err("participants");
    }
    for id in ids {
        for task in ["predict", "edit", "repair"] {
            if !seen.contains(&(id, task, "before")) {
                return Err("baseline");
            }
        }
    }
    let mut retests = 0;
    for ((task, _), people) in issues {
        if people.len() >= 2 {
            for id in people {
                if !seen.contains(&(id, task, "after")) {
                    return Err("retest");
                }
                retests += 1
            }
        }
    }
    Ok(retests)
}
#[test]
fn synthetic() {
    let mut rows = String::new();
    for id in 1..=3 {
        rows += &format!(
            "{id} predict before pass -\n{id} edit before pass -\n{id} repair before fail width\n"
        );
    }
    assert_eq!(audit(&rows), Err("retest"));
    for id in 1..=3 {
        rows += &format!("{id} repair after pass -\n");
    }
    assert_eq!(audit(&rows), Ok(3));
    assert_eq!(audit(&(rows + "2 edit before pass -")), Err("duplicate"))
}
#[cfg(not(test))]
fn main() {
    let path = std::env::args().nth(1).expect("observations file");
    println!(
        "{:?}",
        audit(&std::fs::read_to_string(path).unwrap()).expect("incomplete study")
    )
}
