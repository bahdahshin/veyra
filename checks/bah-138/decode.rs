use std::fs;

fn operands(code: &[u8], save: usize, lea: usize) -> (i32, i32) {
    assert_eq!(&code[..13], &[0x55,0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x53,0x48,0x81,0xec]);
    let frame = i32::from_le_bytes(code[13..17].try_into().unwrap());
    assert!(frame > 0);
    assert_eq!(&code[save..save+3], &[0x49,0x89,0xf7]);
    let op = &code[lea..];
    assert_eq!(op[0..2], [0x48,0x8d]);
    assert_eq!(op[3], 0x24);
    let (disp, n) = match op[2] {
        0x7c => (op[4] as i8 as i32, 5),
        0xbc => (i32::from_le_bytes(op[4..8].try_into().unwrap()), 8),
        _ => panic!("unsupported addressing mode"),
    };
    assert!(disp >= 0);
    assert_eq!(&op[n..n+4], &[0x4c,0x89,0xfe,0xe8], "receiver register");
    (frame, disp)
}

fn main() {
    let root = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    let load = |name: &str| fs::read(root.join(name)).unwrap();
    let ty = load("2ty");
    let expr = load("4expr");
    let expect = load("6expect");
    let pop = load("3pop");
    let (tf, td) = operands(&ty, 0x14, 0x1b2);
    let (ef, ed) = operands(&expr, 0x16, 0xeef);
    for (code, pc, index, length, base) in [
        (&ty, 0xf2, 3, 13, 15),
        (&expr, 0xeb, 12, 13, 15),
        (&expect, 0x6e, 5, 12, 13),
        (&pop, 0x43, 3, 15, 14),
    ] {
        let reg = |r: u8| r & 7;
        let rex = |src: u8, dst: u8| 0x48 | ((src >> 3) << 2) | (dst >> 3);
        let step = &code[pc..pc+12];
        assert_eq!(step[0..3], [rex(0,index),0xff,0xc0 | reg(index)]);
        assert_eq!(step[3..6], [rex(length,index),0x39,0xc0 | reg(length)<<3 | reg(index)]);
        assert_eq!(step[6], 0x73);
        assert_eq!(8 + i16::from(step[7] as i8), 12);
        assert_eq!(step[8..], [rex(index,base),0x89,0x40 | reg(index)<<3 | reg(base),0x18]);
    }
    assert_eq!(expect[0x1af],0x74);
    assert_eq!(0x1b1 + i32::from(expect[0x1b0] as i8), 0x1c1);
    let model = fs::read_to_string("proofs/pop.smt2").unwrap();
    assert!(model.contains("(- saved (ite ty 296 1144))"));
    assert!(model.contains("(ite ty 96 128)"));
    print!("{}", model.replace("(- saved (ite ty 296 1144))",
        &format!("(- saved (ite ty {tf} {ef}))"))
        .replace("(ite ty 96 128)", &format!("(ite ty {td} {ed})")));
}
