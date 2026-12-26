#[allow(dead_code)]
mod device {
    include!(concat!(env!("BASE"), "/checks/bah-109/driver.rs"));
    #[cfg(not(test))]
    pub fn launch(input: &[u32]) -> Result<Vec<u32>, String> {
        cuda::execute("linear", input)
    }
}
#[derive(Clone, Copy)]
struct View<'a> {
    data: &'a [f32],
    shape: [usize; 2],
    stride: [usize; 2],
}
fn pack(input: [View; 3]) -> Result<Vec<u32>, String> {
    let mut packed = Vec::with_capacity(21);
    for (t, [m, n]) in input.into_iter().zip([[3, 2], [2, 5], [1, 5]]) {
        if t.shape != [m, n] {
            return Err(format!("expected {m}x{n}, received {:?}", t.shape));
        }
        for r in 0..m {
            for c in 0..n {
                let index = r
                    .checked_mul(t.stride[0])
                    .and_then(|v| v.checked_add(c.checked_mul(t.stride[1])?))
                    .ok_or("stride overflow")?;
                let v = t.data.get(index).ok_or("truncated tensor")?;
                if !v.is_finite() {
                    return Err("nonfinite lane".into());
                }
                packed.push(v.to_bits());
            }
        }
    }
    Ok(packed)
}
fn fixture() -> [View<'static>; 3] {
    [
        View {
            data: &[1., 2., f32::NAN, 3., 4., f32::NAN, 5., 6.],
            shape: [3, 2],
            stride: [3, 1],
        },
        View {
            data: &[1., 2., 1., 2., 1., 2., 1., 2., 1., 2.],
            shape: [2, 5],
            stride: [1, 2],
        },
        View {
            data: &[-6.; 5],
            shape: [1, 5],
            stride: [5, 1],
        },
    ]
}
#[test]
fn views() {
    let p = pack(fixture()).unwrap();
    assert_eq!(
        p.into_iter().map(f32::from_bits).collect::<Vec<_>>(),
        [1., 2., 3., 4., 5., 6., 1., 1., 1., 1., 1., 2., 2., 2., 2., 2., -6., -6., -6., -6., -6.]
    );
    let mut a = fixture();
    a[0].stride = [usize::MAX, 1];
    assert!(pack(a).is_err());
    a = fixture();
    a[1].shape = [5, 2];
    assert!(pack(a).is_err());
    a = fixture();
    a[0].data = &[1.];
    assert!(pack(a).is_err());
    a = fixture();
    a[0].stride = [2, 1];
    assert!(pack(a).is_err())
}
#[cfg(not(test))]
fn main() -> Result<(), String> {
    let result = device::launch(&pack(fixture())?)?;
    assert_eq!(result.len(), 15);
    for (i, v) in result.into_iter().enumerate() {
        assert_eq!(f32::from_bits(v), [0., 5., 11.][i / 5]);
    }
    Ok(())
}
