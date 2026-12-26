use std::ffi::{c_int, c_void};
extern "C" {
    fn bcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
}
fn main() {
    let native = std::hint::black_box(
        bcmp as unsafe extern "C" fn(*const c_void, *const c_void, usize) -> c_int,
    );
    let mut outcomes = [0usize; 2];
    for word in std::env::args().skip(1) {
        let n = word.len();
        assert!(matches!(n, 1 | 2 | 4));
        for offset in 0..16 {
            for delta in 0..=n {
                let mut data = [0u8; 32];
                data[offset..offset + n].copy_from_slice(word.as_bytes());
                data[offset + delta..offset + delta + n].copy_from_slice(word.as_bytes());
                for p in offset..offset + delta + n {
                    for byte in 0..=255 {
                        let mut sample = data;
                        sample[p] = byte;
                        let a = &sample[offset..offset + n];
                        let b = &sample[offset + delta..offset + delta + n];
                        let expected = (0..n).all(|k| a[k] == b[k]);
                        for (x, y) in [(a, b), (b, a)] {
                            // SAFETY: initialized, shared n-byte views live until return. bcmp is read-only.
                            let actual =
                                unsafe { native(x.as_ptr().cast(), y.as_ptr().cast(), n) == 0 };
                            assert_eq!(actual, expected);
                            outcomes[actual as usize] += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(outcomes.iter().all(|n| *n > 0));
    println!("{outcomes:?}");
}
