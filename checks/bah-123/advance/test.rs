#[derive(Default)]
struct View {
    position: usize,
    revision: u64,
    evidence: Option<(u64, usize)>,
}
impl View {
    fn replace(&mut self, index: usize) {
        self.evidence = None;
        self.revision = self.revision.wrapping_add(1);
        self.position = index
    }
    fn foreign(&mut self, f: impl FnOnce(&mut usize)) {
        self.replace(self.position);
        f(&mut self.position)
    }
    fn prove(&mut self, budget: u8) -> Result<(), &'static str> {
        self.evidence = None;
        if budget == 0 {
            return Err("exhausted");
        }
        if self.position >= 4 {
            return Err("trap");
        }
        self.evidence = Some((self.revision, self.position));
        Ok(())
    }
    fn fresh(&self) -> bool {
        self.evidence == Some((self.revision, self.position))
    }
    fn load(&self, x: &[u8; 4]) -> Option<u8> {
        x.get(self.position).copied()
    }
}
#[test]
fn traces() {
    for start in 0..4 {
        for next in 0..=4 {
            let mut v = View::default();
            v.replace(start);
            v.prove(1).unwrap();
            assert!(v.fresh());
            v.foreign(|i| *i = next);
            assert!(!v.fresh());
            assert_eq!(v.load(&[0, 1, 2, 3]), (next < 4).then_some(next as u8));
            assert_eq!(v.prove(1).is_ok(), next < 4);
            assert_eq!(v.fresh(), next < 4);
            v.replace(start);
            assert!(!v.fresh());
            v.prove(1).unwrap();
            assert_eq!(v.prove(0), Err("exhausted"));
            assert!(!v.fresh());
        }
    }
}
