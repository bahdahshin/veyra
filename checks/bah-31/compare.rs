use std::ffi::{c_int, c_void};
use std::hint::black_box;
extern "C" {
    fn bcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
}

fn native(a: &[u8], b: &[u8]) -> bool {
    assert_eq!(a.len(), b.len());
    let compare =
        black_box(bcmp as unsafe extern "C" fn(*const c_void, *const c_void, usize) -> c_int);
    // SAFETY: both shared slices stay initialized and live for n bytes.
    // bcmp permits overlapping reads and does not retain either argument.
    unsafe { compare(a.as_ptr().cast(), b.as_ptr().cast(), a.len()) == 0 }
}

fn main() {
    let mut total = 0;
    for literal in std::env::args().skip(1) {
        let expected = literal.as_bytes();
        let n = expected.len();
        assert!(matches!(n, 1 | 2 | 4));
        assert!(native(expected, expected));
        let mut caught = false;
        let mut actual = [0xa5; 20];
        let mut other = [0x5a; 20];
        for i in 0..n {
            for j in (if n == 1 { 0 } else { i + 1 })..n {
                for word in 0..(if n == 1 { 256u32 } else { 65536 }) {
                    let left = word as usize % 16;
                    let right = (word as usize / 16) % 16;
                    let a = &mut actual[left..left + n];
                    let b = &mut other[right..right + n];
                    a.copy_from_slice(expected);
                    b.copy_from_slice(expected);
                    a[j] = (word >> 8) as u8;
                    a[i] = word as u8;
                    let equal = (0..n).all(|k| a[k] == b[k]);
                    assert_eq!(native(a, b), equal, "{literal} {a:?}");
                    caught |= (0..n - 1).all(|k| a[k] == b[k]) != equal;
                    total += 1;
                }
            }
        }
        assert!(caught);
    }
    assert!(total > 0);
    println!("checked {total} equal-length comparisons");
}
