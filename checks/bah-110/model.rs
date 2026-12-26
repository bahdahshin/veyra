type Params = [f64; 3];
type Batch = [[f64; 2]; 3];
const X: Batch = [[1., 0.], [0., 1.], [1., 1.]];
const TARGET: [f64; 3] = [2., 3., 4.];
fn forward(x: Batch, p: Params) -> [f64; 3] {
    x.map(|[a, b]| a * p[0] + b * p[1] + p[2])
}
fn loss(x: Batch, p: Params) -> f64 {
    forward(x, p)
        .into_iter()
        .zip(TARGET)
        .map(|(z, t)| (z.max(0.) - t).powi(2))
        .sum()
}
fn backward(x: Batch, p: Params) -> (Batch, Params) {
    let mut dx = [[0.; 2]; 3];
    let mut dp = [0.; 3];
    for (i, z) in forward(x, p).into_iter().enumerate() {
        let g = if z > 0. { 2. * (z - TARGET[i]) } else { 0. };
        for j in 0..2 {
            dx[i][j] = g * p[j];
            dp[j] += x[i][j] * g;
        }
        dp[2] += g;
    }
    (dx, dp)
}
fn close(a: f64, b: f64) {
    assert!(
        a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-7 + 1e-6 * b.abs(),
        "{a} versus {b}"
    );
}
#[test]
fn gradients() {
    const H: f64 = 1e-6;
    let p = [1., 1., 1.];
    let (dx, dp) = backward(X, p);
    assert_eq!(dp, [-2., -4., -4.]);
    assert_eq!(backward(X, [0.; 3]), ([[0.; 2]; 3], [0.; 3]));
    for i in 0..3 {
        let mut plus = p;
        let mut minus = p;
        plus[i] += H;
        minus[i] -= H;
        close(dp[i], (loss(X, plus) - loss(X, minus)) / (2. * H));
        for j in 0..2 {
            let mut plus = X;
            let mut minus = X;
            plus[i][j] += H;
            minus[i][j] -= H;
            close(dx[i][j], (loss(plus, p) - loss(minus, p)) / (2. * H));
        }
    }
}
#[test]
fn train_and_reload() {
    let mut seed = 51u32;
    let mut p: Params = std::array::from_fn(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        0.1 + 0.2 * seed as f64 / u32::MAX as f64
    });
    let before = loss(X, p);
    for _ in 0..300 {
        let (_, g) = backward(X, p);
        for i in 0..3 {
            p[i] -= 0.05 * g[i];
        }
    }
    assert!(loss(X, p) < before * 0.001);
    let file = std::env::var_os("WEIGHTS").unwrap();
    std::fs::write(
        &file,
        p.into_iter().flat_map(f64::to_le_bytes).collect::<Vec<_>>(),
    )
    .unwrap();
    let data = std::fs::read(file).unwrap();
    assert_eq!(data.len(), 24);
    let restored =
        std::array::from_fn(|j| f64::from_le_bytes(data[j * 8..j * 8 + 8].try_into().unwrap()));
    assert_eq!(forward(X, restored), forward(X, p));
}
