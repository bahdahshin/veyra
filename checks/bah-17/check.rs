#[derive(Clone, Copy, PartialEq, Debug)]
struct Block {
    generation: u32,
    address: usize,
    len: usize,
    capacity: usize,
    loan: bool,
}
impl Block {
    fn read(&self, id: u32, start: usize, count: usize) -> bool {
        !self.loan
            && self.generation == id
            && start.checked_add(count).is_some_and(|n| n <= self.len)
    }
    fn resize(self, capacity: usize, address: Option<usize>) -> Option<Self> {
        if self.loan {
            return None;
        }
        match address {
            None => Some(self),
            Some(base) => Some(Self {
                generation: self.generation.checked_add(1)?,
                address: base,
                len: self.len.min(capacity),
                capacity,
                loan: false,
            }),
        }
    }
}
#[test]
fn all_prefixes() {
    for capacity in 1..=8 {
        for len in 0..=capacity {
            let old = Block {
                generation: 1,
                address: 8,
                capacity,
                len,
                loan: false,
            };
            let borrowed = Block { loan: true, ..old };
            assert!(!borrowed.read(1, 0, len));
            assert_eq!(borrowed.resize(4, Some(8)), None);
            assert_eq!(old.resize(4, None), Some(old));
            for new_capacity in 1..=8 {
                let mut bytes: Vec<u8> = (0..len as u8).collect();
                bytes.truncate(new_capacity);
                bytes.reserve(new_capacity - bytes.len());
                for base in [8, 32] {
                    let b = old.resize(new_capacity, Some(base)).unwrap();
                    assert_eq!(b.len, bytes.len());
                    assert!(b.len <= b.capacity);
                    for i in 0..=8 {
                        assert!(!b.read(old.generation, i, 1));
                        assert_eq!(b.read(b.generation, i, 1), bytes.get(i).is_some());
                        if let Some(byte) = bytes.get(i) {
                            assert_eq!(*byte, i as u8)
                        }
                        if i < b.len && old.address == base {
                            assert_eq!(old.address + i, b.address + i);
                            assert!(!b.read(1, i, 1));
                        }
                    }
                    assert!(!b.read(b.generation, usize::MAX, 1));
                }
            }
        }
    }
}
