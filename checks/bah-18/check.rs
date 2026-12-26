use std::{
    cell::Cell,
    collections::BTreeMap,
    panic::{catch_unwind, AssertUnwindSafe},
    rc::Rc,
};
struct Tracked(usize, Rc<Vec<Cell<usize>>>);
impl Drop for Tracked {
    fn drop(&mut self) {
        let count = &self.1[self.0];
        count.set(count.get() + 1);
    }
}
fn transfer(counts: Rc<Vec<Cell<usize>>>, stop: usize, unwind: bool) -> Result<(), usize> {
    let mut map = BTreeMap::new();
    let values: Vec<_> = (0..counts.len())
        .map(|id| Box::new(Tracked(id, counts.clone())))
        .collect();
    for (step, v) in values.into_iter().enumerate() {
        if step == stop {
            if unwind {
                panic!("controlled unwind")
            }
            return Err(step);
        }
        let old = map.insert(step % 3, v);
        if let Some(prev) = old {
            assert_eq!(prev.0, step - 3);
        }
    }
    Ok(())
}
#[test]
fn exits() {
    for n in 0..=12 {
        for stop in 0..=n {
            for panic in [false, true] {
                let c: Rc<Vec<Cell<usize>>> = Rc::new((0..n).map(|_| Cell::new(0)).collect());
                let result = catch_unwind(AssertUnwindSafe(|| transfer(c.clone(), stop, panic)));
                match result {
                    Err(_) => assert!(panic && stop < n),
                    Ok(Err(k)) => assert!(!panic && k == stop && stop < n),
                    Ok(Ok(())) => assert_eq!(stop, n),
                }
                assert!(c.iter().all(|x| x.get() == 1));
                assert_eq!(Rc::strong_count(&c), 1);
            }
        }
    }
}
#[test]
fn failed_capacity_preserves_prefix() {
    let mut v = vec![String::from("α"), String::from("β")];
    let old = v.clone();
    let ptr = v.as_ptr();
    assert!(v.try_reserve(usize::MAX).is_err());
    assert_eq!(v, old);
    assert_eq!(ptr, v.as_ptr());
}
