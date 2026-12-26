// LP64 CBLAS ABI. All slices are statically sized and densely row-major.
use std::{hint::black_box as hide, time::Instant};
const N: usize = 33;
const L: usize = N * N;
type Matrix = [f32; L];
extern "C" {
    fn cblas_sgemm(
        layout: i32,
        ta: i32,
        tb: i32,
        m: i32,
        n: i32,
        k: i32,
        alpha: f32,
        a: *const f32,
        lda: i32,
        b: *const f32,
        ldb: i32,
        beta: f32,
        c: *mut f32,
        ldc: i32,
    );
    fn cblas_sdot(n: i32, x: *const f32, incx: i32, y: *const f32, incy: i32) -> f32;
}
fn mat(a: &Matrix, b: &Matrix, blas: bool) -> Matrix {
    let mut c = [0.; L];
    if blas {
        let n = N as i32;
        // SAFETY: row-major, no transpose, leading dimension N for three N*N
        // matrices. Only c is written, and it is disjoint from the inputs.
        unsafe {
            cblas_sgemm(
                101,
                111,
                111,
                n,
                n,
                n,
                1.,
                a.as_ptr(),
                n,
                b.as_ptr(),
                n,
                0.,
                c.as_mut_ptr(),
                n,
            )
        }
    } else {
        for i in 0..N {
            for j in 0..N {
                for k in 0..N {
                    c[i * N + j] += a[i * N + k] * b[k * N + j]
                }
            }
        }
    }
    c
}
fn dot(a: &Matrix, b: &Matrix, blas: bool) -> f32 {
    if blas {
        // SAFETY: both matrices have L contiguous f32 values, stride 1.
        unsafe { cblas_sdot(L as i32, a.as_ptr(), 1, b.as_ptr(), 1) }
    } else {
        a.iter().zip(b).map(|(x, y)| x * y).sum()
    }
}
fn step(a: &Matrix, b: &Matrix, blas: bool) -> f32 {
    let y = mat(a, b, blas);
    let grad = std::array::from_fn(|i| 2. * (0.5 * y[i] - 1.));
    0.5 - 0.01 * dot(&y, &grad, blas) / L as f32
}
fn bench<T>(label: &str, blas: bool, f: impl Fn() -> T) {
    for _ in 0..3 {
        hide(f());
    }
    let mut times = [0u128; 7];
    for v in &mut times {
        let t = Instant::now();
        for _ in 0..64 {
            hide(f());
        }
        *v = t.elapsed().as_nanos()
    }
    times.sort_unstable();
    let median = times[3];
    let mut mad = times.map(|x| x.abs_diff(median));
    mad.sort_unstable();
    let limit = median + (6 * mad[3]).max(median / 10);
    println!("{label} blas={blas} sorted_ns={times:?} median_ns={median} advisory_ns={limit}")
}
fn main() {
    let a: Matrix = std::array::from_fn(|i| (i % 5) as f32 / 8.);
    let b: Matrix = std::array::from_fn(|i| (i % 7) as f32 / 8.);
    let ones = [1.; L];
    let x = mat(&a, &b, false);
    let close =
        |a: f32, b: f32| a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-5 + 1e-5 * b.abs();
    assert!(x.iter().zip(mat(&a, &b, true)).all(|(&u, v)| close(u, v)));
    assert!(close(dot(&x, &ones, false), dot(&x, &ones, true)));
    assert!(close(step(&a, &b, false), step(&a, &b, true)));
    println!("cpu 33x33 f32 warmups=3 batch=64 transfers_ns=0");
    for blas in [false, true] {
        bench("matmul", blas, || mat(hide(&a), hide(&b), blas));
        bench("reduce", blas, || dot(hide(&x), hide(&ones), blas));
        bench("train", blas, || step(hide(&a), hide(&b), blas));
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    println!(
        "{}",
        status.lines().find(|x| x.starts_with("VmHWM:")).unwrap()
    );
}
