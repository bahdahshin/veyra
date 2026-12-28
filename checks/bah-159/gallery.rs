include!("../bah-112/model.rs");
#[test]
fn repairs() {
    let text = include_str!("typed.txt");
    let p = check(text).unwrap();
    assert_eq!(format(&format(text)), text);
    let plain = Program::load(&text.replace("result: u8", "result")).unwrap();
    assert_eq!(plain.reports, p.reports);
    assert_eq!(
        plain.reference_output().unwrap(),
        p.reference_output().unwrap()
    );
    for (site, gap, format) in [
        ("x: u8", "x", "x: TYPE"),
        ("-> u8 {", "{", "-> TYPE {"),
        ("result: u8", "result", "result: TYPE"),
    ] {
        let broken = text.replacen(site, gap, 1);
        assert!(check(&broken).unwrap_err().contains("u8"));
        let candidates = ["u8", "u32", "bool"]
            .into_iter()
            .filter(|ty| check(&text.replacen(site, &format.replace("TYPE", ty), 1)).is_ok())
            .collect::<Vec<_>>();
        assert_eq!(candidates, ["u8"]);
    }
}
#[test]
fn borrowed_transform() {
    fn transform(bytes: &[u8], i: usize) -> Result<u8, ()> {
        bytes.get(i).map(|v| v.wrapping_add(1)).ok_or(())
    }
    for b in 0..=255u8 {
        for i in 0..=1 {
            match transform(&[b], i) {
                Ok(x) => assert_eq!((i, x), (0, b.wrapping_add(1))),
                Err(()) => assert_eq!(i, 1),
            }
        }
    }
}
