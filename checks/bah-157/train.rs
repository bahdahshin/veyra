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
fn supported(features: &[f32], saved: &Values) -> bool {
    features
        .iter()
        .chain(saved)
        .all(|v| v.is_finite() && *v >= 0.)
}
fn reverse(saved: Values, gpu: bool) -> Values {
    assert!(supported(&X, &saved));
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
const HEADER: &[u8] = b"VY157 f32le 2x5+5\n";
fn decode(bytes: &[u8]) -> Result<Values, &'static str> {
    let data = bytes
        .strip_prefix(HEADER)
        .ok_or("incompatible model shape or format")?;
    if data.len() != 60 {
        return Err("wrong weight byte count");
    }
    let q: Values =
        std::array::from_fn(|i| f32::from_le_bytes(data[4 * i..4 * i + 4].try_into().unwrap()));
    if !q.iter().all(|v| v.is_finite()) {
        return Err("nonfinite weight");
    }
    Ok(q)
}
fn initial() -> Values {
    let mut seed = 19u32;
    std::array::from_fn(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (1 + (seed >> 28)) as f32 / 32.
    })
}
fn cpu_step(p: Values) -> Values {
    let g = reverse(dense(X, p, false), false);
    std::array::from_fn(|i| p[i] - 0.03125 * g[i])
}
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let path = &args[1];
    let gpu = cfg!(cuda);
    let mut p = initial();
    let mut reference = p;
    if args.get(2).map(String::as_str) == Some("reload") {
        let q = decode(&fs::read(path).map_err(|e| e.to_string())?)?;
        for _ in 0..8 {
            reference = cpu_step(reference);
        }
        compare(q, reference);
        let y = dense(X, q, gpu);
        compare(y, dense(X, reference, false));
        let g = reverse(y, gpu);
        compare(g, reverse(dense(X, reference, false), false));
        println!("reload cuda={gpu} params={q:?} forward={y:?} gradients={g:?}");
        return Ok(());
    }
    assert!(!supported(&[-1.], &[0.; 15]));
    assert!(!supported(&X, &[-1.; 15]));
    let mut malformed = HEADER.to_vec();
    malformed.extend_from_slice(&[0; 60]);
    assert!(decode(&malformed).is_ok());
    malformed.extend_from_slice(&[1]);
    assert!(decode(&malformed).is_err());
    malformed.pop();
    malformed[HEADER.len()..HEADER.len() + 4].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(decode(&malformed).is_err());
    malformed[12] = b'9';
    assert_eq!(
        decode(&malformed).unwrap_err(),
        "incompatible model shape or format"
    );
    println!("seed=19 shapes=3x2,2x5,5 lr=0.03125 input={X:?} initial={p:?}");
    compare(reverse([0.; 15], gpu), [0.; 15]);
    compare(
        reverse([1.; 15], gpu),
        std::array::from_fn(|i| if i < 10 { 2. } else { 3. }),
    );
    let before = loss(dense(X, p, gpu));
    for step in 0..8 {
        let saved = dense(X, p, gpu);
        let grad = reverse(saved, gpu);
        compare(saved, dense(X, reference, false));
        compare(grad, reverse(dense(X, reference, false), false));
        for i in 0..15 {
            if step == 0 {
                let mut a = p;
                let mut b = p;
                a[i] += 0.001;
                b[i] -= 0.001;
                let fd = (loss(dense(X, a, false)) - loss(dense(X, b, false))) / 0.002;
                println!("lane={i} central_difference={fd} gradient={}", grad[i]);
                assert!((fd - grad[i]).abs() <= 0.01 * grad[i].abs().max(1.));
            }
        }
        for i in 0..15 {
            p[i] -= 0.03125 * grad[i];
        }
        reference = cpu_step(reference);
        compare(p, reference);
        println!("step={step} forward={saved:?} gradient={grad:?} updated={p:?}");
    }
    let after = loss(dense(X, p, gpu));
    assert!(before.is_finite() && after.is_finite() && after < before);
    let mut bytes = HEADER.to_vec();
    bytes.extend(p.into_iter().flat_map(f32::to_le_bytes));
    assert_eq!(decode(&bytes)?, p);
    fs::write(path, bytes).map_err(|e| e.to_string())?;
    println!("cuda={gpu} loss {before} -> {after}");
    Ok(())
}
