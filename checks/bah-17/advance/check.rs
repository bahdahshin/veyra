use std::ops::Range;
fn disjoint(a: Range<usize>, b: Range<usize>) -> bool {
    a.is_empty() || b.is_empty() || a.end <= b.start || b.end <= a.start
}
fn main() {
    for n in 0..=32 {
        for split in 0..=n {
            for cut in split..=n {
                let mut bytes: Vec<u8> = (0..n as u8).collect();
                let base = bytes.as_ptr();
                let (left, right) = bytes.split_at_mut(split);
                let (mid, last) = right.split_at_mut(cut - split);
                let regions = [0..split, split..cut, cut..n];
                for i in 0..3 {
                    for j in i + 1..3 {
                        assert!(disjoint(regions[i].clone(), regions[j].clone()));
                    }
                }
                if cut < n {
                    assert!(!disjoint(cut..cut + 1, cut..n));
                }
                for (j, slice) in [left, mid, last].into_iter().enumerate() {
                    assert_eq!(slice.len(), regions[j].len());
                    assert_eq!(slice.as_ptr().addr(), base.addr() + regions[j].start);
                    for x in slice {
                        *x += 10 * (1 + j as u8);
                    }
                }
                let moved = bytes;
                assert_eq!(moved.as_ptr(), base);
                for (i, x) in moved.iter().enumerate() {
                    assert_eq!(
                        *x,
                        i as u8
                            + if i < split {
                                10
                            } else if i < cut {
                                20
                            } else {
                                30
                            }
                    );
                }
            }
        }
    }
}
