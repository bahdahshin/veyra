use std::{
    cell::RefCell,
    collections::BTreeSet,
    panic::{catch_unwind, AssertUnwindSafe},
};
thread_local! {static DROPS:RefCell<[usize;16]>=const{RefCell::new([0;16])};}
#[derive(Ord, PartialOrd, Eq, PartialEq)]
struct Key(usize);
impl Drop for Key {
    fn drop(&mut self) {
        DROPS.with_borrow_mut(|d| d[self.0] += 1);
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for n in 0..=16 {
        for stop in 0..=n {
            DROPS.with_borrow_mut(|d| d.fill(0));
            let mut set: BTreeSet<_> = (0..n).map(Key).collect();
            let mut seen = vec![];
            let r = catch_unwind(AssertUnwindSafe(|| {
                for k in set.extract_if(.., |k| {
                    if k.0 == stop {
                        panic!("cut")
                    }
                    seen.push(k.0);
                    k.0 % 2 == 0
                }) {
                    drop(k);
                }
            }));
            assert_eq!(r.is_err(), stop < n);
            assert_eq!(seen, (0..stop).collect::<Vec<_>>());
            let removed = |i: usize| i < stop && i % 2 == 0;
            assert!(set.iter().map(|k| k.0).eq((0..n).filter(|&i| !removed(i))));
            DROPS.with_borrow(|d| assert_eq!(*d, std::array::from_fn(|i| removed(i) as usize)));
            drop(set);
            DROPS.with_borrow(|d| assert_eq!(*d, std::array::from_fn(|i| (i < n) as usize)));
        }
    }
}
