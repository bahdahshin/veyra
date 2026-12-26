use std::collections::BTreeMap;

#[derive(Clone)]
struct Insn<'a> {
    bytes: Vec<u8>,
    relocation: &'a str,
}
type Frame<'a> = BTreeMap<usize, Insn<'a>>;

fn frame<'a>(text: &'a str, name: &str) -> Frame<'a> {
    let mut result = Frame::new();
    let mut active = false;
    let mut found = 0;
    for line in text.lines() {
        if line.ends_with(">:") {
            active = line.contains("5veyraNt") && line.ends_with(&format!("6Parser{name}>:"));
            found += usize::from(active);
        }
        if !active {
            continue;
        }
        let Some((off, rest)) = line.trim().split_once(":\t") else {
            continue;
        };
        let pc = usize::from_str_radix(off, 16).unwrap();
        let (raw, relocation) = rest.split_once('\t').unwrap();
        let bytes = raw
            .split_ascii_whitespace()
            .map(|hex| u8::from_str_radix(hex, 16).unwrap())
            .collect();
        assert!(result.insert(pc, Insn { bytes, relocation }).is_none());
    }
    assert_eq!(found, 1, "{name}");
    result
}

fn seq(f: &Frame, mut pc: usize, expected: &[&str]) -> usize {
    for pattern in expected {
        let bytes = &f[&pc].bytes;
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, *pattern, "at {pc:x}");
        pc += bytes.len();
    }
    pc
}
fn target(f: &Frame, pc: usize, equal: bool) -> usize {
    let bytes = &f[&pc].bytes;
    let delta = match bytes.as_slice() {
        [0x73, d] if !equal => *d as i8 as i32,
        [0x74, d] if equal => *d as i8 as i32,
        [0x0f, 0x83, a, b, c, d] if !equal => i32::from_le_bytes([*a, *b, *c, *d]),
        _ => panic!("unexpected branch at {pc:x}"),
    };
    let dest = (pc + bytes.len())
        .checked_add_signed(delta as isize)
        .unwrap();
    assert!(f.contains_key(&dest));
    dest
}
fn call(f: &Frame, pc: usize, direct: bool, suffix: &str) -> usize {
    let (op, kind, at) = if direct {
        ("e800000000", "PLT32", pc + 1)
    } else {
        ("ff1500000000", "GOTPCREL", pc + 2)
    };
    let line = f[&pc].relocation;
    assert!(line.contains(&format!("{at:x}: R_X86_64_{kind}\t")) && line.ends_with(suffix));
    seq(f, pc, &[op])
}
fn bounds(f: &Frame, start: usize, compare: &str, fall: usize, args: &[&str]) {
    let pc = seq(f, start, &[compare]);
    assert_eq!(pc + f[&pc].bytes.len(), fall);
    assert!(f.contains_key(&fall));
    let bad = target(f, pc, false);
    let args_pc = seq(f, bad, &["488d1500000000"]);
    let panic = seq(f, args_pc, args);
    call(f, panic, false, "18panic_bounds_check-0x4");
}
fn sticky(f: &Frame, start: usize, inc: &str, compare: &str, store: &str) {
    let pc = seq(f, start, &[inc, compare]);
    let next = seq(f, pc + f[&pc].bytes.len(), &[store]);
    assert_eq!(target(f, pc, false), next);
}
fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let pop = frame(&text, "3pop");
    let ty = frame(&text, "2ty");
    let expr = frame(&text, "4expr");
    let expect = frame(&text, "6expect");
    bounds(&pop, 0x13, "4c39fb", 0x18, &["4889df", "4c89fe"]);
    bounds(&ty, 0xba, "4c39eb", 0xc3, &["4889df", "4c89ee"]);
    bounds(&expr, 0xba, "4d39ec", 0xc3, &["4c89e7", "4c89ee"]);
    bounds(&expect, 0x28, "4c39e5", 0x31, &["4889ef", "4c89e6"]);
    sticky(&pop, 0x43, "48ffc3", "4c39fb", "49895e18");
    sticky(&ty, 0xf2, "48ffc3", "4c39eb", "49895f18");
    sticky(&expr, 0xeb, "49ffc4", "4d39ec", "4d896718");
    sticky(&expect, 0x6e, "48ffc5", "4c39e5", "49896d18");
    for (f, pc, lea) in [
        (&ty, 0x1b2, "488d7c2460"),
        (&expr, 0xeef, "488dbc2480000000"),
    ] {
        let setup = seq(f, pc, &[lea, "4c89fe"]);
        call(f, setup, true, "6Parser3pop-0x4");
    }
    let zero = seq(&expect, 0x1a7, &["488b742408", "4885f6"]);
    let drop = seq(
        &expect,
        zero + expect[&zero].bytes.len(),
        &["488b7c2410", "ba01000000"],
    );
    let resume = call(&expect, drop, false, "___rust_dealloc-0x4");
    assert_eq!(target(&expect, zero, true), resume);
    let tail = seq(&expect, resume, &["4889df"]);
    call(&expect, tail, true, "_Unwind_Resume-0x4");
}
