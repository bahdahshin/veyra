fn close(a: f32, b: f32) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-5 + 1e-5 * b.abs()
}
#[test]
fn tolerance() {
    assert!(close(1.00001, 1.));
    for v in [f32::INFINITY, f32::NAN, 1.1] {
        assert!(!close(v, v.min(1.)));
        assert!(!close(1., v));
    }
}
#[allow(dead_code)]
mod kernel {
    include!(concat!(env!("BASE"), "/checks/bah-109/driver.rs"));
    #[cfg(not(test))]
    pub fn dense(words: &[u32]) -> Result<Vec<u32>, String> {
        assert!(cuda::execute("linear", &[1]).is_err());
        assert!(cuda::execute("unknown", words).is_err());
        let first = cuda::execute("linear", words)?;
        for _ in 0..3 {
            assert_eq!(first, cuda::execute("linear", words)?);
        }
        Ok(first)
    }
}
#[cfg(not(test))]
fn main() -> Result<(), String> {
    extern "C" {
        fn cblas_saxpy(n: i32, a: f32, x: *const f32, incx: i32, y: *mut f32, incy: i32);
    }
    let x: Vec<_> = (0..21).map(|i| i as f32 - 10.).collect();
    let mut y = [1f32; 21];
    // SAFETY: disjoint 21-element arrays, unit strides, default LP64 CBLAS.
    unsafe {
        cblas_saxpy(21, 0.25, x.as_ptr(), 1, y.as_mut_ptr(), 1);
    }
    let actual = kernel::dense(&y.map(f32::to_bits))?;
    assert_eq!(actual.len(), 15);
    for (i, bits) in actual.into_iter().enumerate() {
        let (r, c) = (i / 5, i % 5);
        let expected = y[r * 2] * y[c + 6] + y[r * 2 + 1] * y[c + 11] + y[c + 16];
        assert!(close(f32::from_bits(bits), expected.max(0.)));
    }
    println!("BLAS producer and dense kernel matched");
    Ok(())
}
