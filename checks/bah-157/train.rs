use std::fs;
extern "C" {
    fn vy_fn_reverse(active: bool, incoming: u32) -> u32;
}
#[cfg(cuda)]
#[allow(dead_code)]
mod device {
    include!(concat!(env!("BASE"), "/checks/bah-109/driver.rs"));
    pub fn launch(values: &[f32]) -> Vec<f32> {
        cuda::execute(
            "linear",
            &values.iter().map(|f| f.to_bits()).collect::<Vec<_>>(),
        )
        .unwrap()
        .into_iter()
        .map(f32::from_bits)
        .collect()
    }
}
const X: [f32; 6] = [1., 0., 0., 1., 1., 1.];
type Values = [f32; 15];
fn dense(x: [f32; 6], p: Values, gpu: bool) -> Values {
    if gpu {
        #[cfg(cuda)]
        return device::launch(&[&x[..], &p[..]].concat())
            .try_into()
            .unwrap();
        #[cfg(not(cuda))]
        panic!("GPU unavailable");
    }
    std::array::from_fn(|i| {
        let (r, c) = (i / 5, i % 5);
        (x[2 * r] * p[c] + x[2 * r + 1] * p[5 + c] + p[10 + c]).max(0.)
    })
}
fn loss(y: Values) -> f32 {
    y.iter().map(|v| v * v * 0.5).sum()
}
fn reverse(saved: Values, gpu: bool) -> Values {
    assert!(saved.iter().all(|v| v.is_finite() && *v >= 0.));
    // SAFETY: generated signature is extern C (bool, u32) -> u32.
    let g = saved.map(|v| f32::from_bits(unsafe { vy_fn_reverse(v > 0., v.to_bits()) }));
    if !gpu {
        return std::array::from_fn(|i| {
            (0..3)
                .map(|r| g[r * 5 + i % 5] * if i < 10 { X[2 * r + i / 5] } else { 1. })
                .sum()
        });
    }
    assert!(X.iter().all(|v| *v >= 0.));
    let mut accum = [0.; 15];
    for r in [0, 2] {
        let col = |j: usize| {
            [X[0], X[2], X[4], 0., X[1], X[3], X[5], 0., 1., 1., 1., 0.][j / 2 * 4 + r + j % 2]
        };
        let mut tile = [0.; 15];
        let n = (15 - r * 5).min(10);
        tile[..n].copy_from_slice(&g[r * 5..r * 5 + n]);
        let partial = dense(std::array::from_fn(col), tile, true);
        for (a, v) in accum.iter_mut().zip(partial) {
            *a += v;
        }
    }
    accum
}
fn compare(a: Values, b: Values) {
    for (x, y) in a.into_iter().zip(b) {
        assert!(x.is_finite() && y.is_finite() && (x - y).abs() <= 1e-5 + y.abs() * 1e-5);
    }
}
fn main() {
    let gpu = cfg!(cuda);
    let mut seed = 19u32;
    let mut p: Values = std::array::from_fn(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (1 + (seed >> 28)) as f32 / 32.
    });
    compare(reverse([0.; 15], gpu), [0.; 15]);
    compare(
        reverse([1.; 15], gpu),
        std::array::from_fn(|i| if i < 10 { 2. } else { 3. }),
    );
    let before = loss(dense(X, p, gpu));
    for step in 0..8 {
        let saved = dense(X, p, gpu);
        let grad = reverse(saved, gpu);
        compare(saved, dense(X, p, false));
        compare(grad, reverse(saved, false));
        for i in 0..15 {
            if step == 0 {
                let mut a = p;
                let mut b = p;
                a[i] += 0.001;
                b[i] -= 0.001;
                let fd = (loss(dense(X, a, false)) - loss(dense(X, b, false))) / 0.002;
                assert!((fd - grad[i]).abs() <= 0.01 * grad[i].abs().max(1.));
            }
        }
        for i in 0..15 {
            p[i] -= 0.03125 * grad[i];
        }
    }
    let path = std::env::args().nth(1).unwrap();
    fs::write(
        &path,
        p.into_iter().flat_map(f32::to_le_bytes).collect::<Vec<_>>(),
    )
    .unwrap();
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.len(), 60);
    let q =
        std::array::from_fn(|i| f32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap()));
    assert_eq!(p, q);
    let y = dense(X, q, gpu);
    compare(y, dense(X, p, false));
    compare(reverse(y, gpu), reverse(dense(X, p, false), false));
    assert!(loss(y) < before);
    println!("cuda={gpu} loss {before} -> {}", loss(y));
}
