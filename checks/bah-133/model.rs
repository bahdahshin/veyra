use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};
include!("publish.rs");
#[derive(Debug, Eq, PartialEq, Clone, Copy, Hash)]
enum Phase {
    Create,
    Read,
    Write,
    Stat,
    Permissions,
    Close,
    Rename(u8),
    Cleanup,
    Error,
    Done,
}
use Phase::*;
#[derive(Debug, Eq, PartialEq, Clone, Copy, Hash)]
enum Stage {
    Other,
    Absent,
    Owned,
}
use Stage::*;
fn explore(broken: bool) -> bool {
    let mut seen = HashSet::new();
    let mut stack = vec![(Create, Absent, false), (Create, Other, false)];
    while let Some(state @ (p, s, replaced)) = stack.pop() {
        if !seen.insert(state) {
            continue;
        }
        if replaced != (p == Done) || (p == Cleanup && s != Owned) || (p == Done && s != Absent) {
            return false;
        }
        match p {
            Create => {
                stack.push((if broken { Cleanup } else { Error }, s, false));
                if s == Absent {
                    stack.push((Read, Owned, false))
                }
            }
            Read | Write | Stat | Permissions | Close => {
                assert_eq!(s, Owned);
                if p != Close {
                    stack.push((Cleanup, s, false))
                }
                let next = match p {
                    Read => Write,
                    Write => Stat,
                    Stat => Permissions,
                    Permissions => Close,
                    _ => Rename(0),
                };
                stack.push((next, s, false));
            }
            Rename(n) => {
                assert_eq!(s, Owned);
                stack.extend([(Done, Absent, true), (Cleanup, s, false)]);
                if n < 5 {
                    stack.push((Rename(n + 1), s, false))
                }
            }
            Cleanup => stack.extend([(Error, Absent, false), (Error, Owned, false)]),
            Done | Error => {}
        }
    }
    seen.contains(&(Done, Absent, true))
        && seen.contains(&(Error, Owned, false))
        && seen.contains(&(Error, Other, false))
}
fn main() {
    assert!(explore(false));
    assert!(!explore(true));
    let (b, s, out) = (Path::new("binary"), Path::new("stage"), Path::new("out"));
    fs::write(out, b"old").unwrap();
    assert!(publish(b, s, out, |_| {}).is_err());
    assert!(!s.exists());
    fs::write(s, b"other").unwrap();
    fs::write(b, b"new").unwrap();
    assert!(publish(b, s, out, |_| {}).is_err());
    assert_eq!(fs::read(s).unwrap(), b"other");
    fs::remove_file(s).unwrap();
    fs::create_dir("existing").unwrap();
    assert!(publish(b, s, Path::new("existing"), |_| {}).is_err());
    assert!(!s.exists());
    assert_eq!(fs::read(out).unwrap(), b"old");
    publish(b, s, out, |_| {}).unwrap();
    assert_eq!(fs::read(out).unwrap(), b"new");
    assert!(!s.exists());
}
