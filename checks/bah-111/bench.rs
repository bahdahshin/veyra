use std::{hint::black_box, time::Instant};
const N: usize = 33;
fn close(x: f32, y: f32) -> bool {
    x.is_finite() && y.is_finite() && (x - y).abs() <= 1e-5 + 1e-5 * y.abs()
}
fn product<const TRANSPOSED: bool>(a: &[f32], b: &[f32]) -> Vec<f32> {
    let mut c = vec![0.; N * N];
    for i in 0..N {
        for j in 0..N {
            let mut sum = 0.;
            for k in 0..N {
                sum += a[i * N + k] * b[if TRANSPOSED { j * N + k } else { k * N + j }];
            }
            c[i * N + j] = sum;
        }
    }
    c
}
fn reduce(x: &[f32]) -> f32 {
    x.iter().copied().sum()
}
fn blocked(x: &[f32]) -> f32 {
    x.chunks(16).map(reduce).sum()
}
fn gradient(y: &[f32]) -> f32 {
    y.iter().map(|v| 2. * (0.5 * v - 1.) * v).sum::<f32>() / y.len() as f32
}
fn train<const T: bool>(a: &[f32], b: &[f32]) -> f32 {
    0.5 - 0.01 * gradient(&product::<T>(a, b))
}
fn sample<T>(name: &str, f: impl Fn() -> T) {
    for _ in 0..2 {
        black_box(f());
    }
    let mut samples = [0; 7];
    for sample in &mut samples {
        let t = Instant::now();
        for _ in 0..64 {
            black_box(f());
        }
        *sample = t.elapsed().as_nanos();
    }
    samples.sort_unstable();
    let mut deviation = samples.map(|x| x.abs_diff(samples[3]));
    deviation.sort_unstable();
    println!(
        "{name} samples_ns={samples:?} median_ns={} mad_ns={}",
        samples[3], deviation[3]
    );
}
fn main() {
    let a: Vec<f32> = (0..N * N).map(|i| (i % 5) as f32 / 8.).collect();
    let b: Vec<f32> = (0..N * N).map(|i| (i % 7) as f32 / 8.).collect();
    let start = Instant::now();
    let t: Vec<_> = (0..N * N).map(|i| b[i % N * N + i / N]).collect();
    println!(
        "target=cpu shape={N}x{N} dtype=f32 warmups=2 batch=64 transfers_ns=0 transpose_ns={}",
        start.elapsed().as_nanos()
    );
    let x = product::<false>(&a, &b);
    let y = product::<true>(&a, &t);
    assert!(x.iter().zip(&y).all(|(&u, &v)| close(u, v)));
    assert!(close(reduce(&x), blocked(&y)));
    let analytic = (y
        .iter()
        .map(|&v| (v as f64).powi(2) - 2. * v as f64)
        .sum::<f64>()
        / y.len() as f64) as f32;
    assert!(close(gradient(&x), analytic) && close(gradient(&y), analytic));
    assert!(close(train::<true>(&a, &t), train::<false>(&a, &b)));
    assert!(!close(f32::NAN, f32::NAN) && !close(f32::INFINITY, f32::INFINITY));
    if std::env::args().any(|x| x == "--measure") {
        sample("matmul", || product::<false>(black_box(&a), black_box(&b)));
        sample("transposed", || {
            product::<true>(black_box(&a), black_box(&t))
        });
        sample("sum", || reduce(black_box(&x)));
        sample("blocked", || blocked(black_box(&y)));
        sample("train", || train::<false>(black_box(&a), black_box(&b)));
        sample("train_transposed", || {
            train::<true>(black_box(&a), black_box(&t))
        });
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        if let Some(row) = status.lines().find(|s| s.starts_with("VmHWM:")) {
            println!("{row}");
        }
    }
}
