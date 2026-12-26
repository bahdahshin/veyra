use std::rc::Rc;
type R<T> = Result<T, String>;

#[derive(Clone, Debug)]
struct CpuF32 {
    shape: Vec<usize>,
    strides: Vec<usize>,
    storage: Rc<Vec<f32>>,
}
fn layout(shape: &[usize]) -> R<(usize, Vec<usize>)> {
    let mut count = 1usize;
    let mut strides = vec![0; shape.len()];
    for (i, &d) in shape.iter().enumerate().rev() {
        strides[i] = count;
        count = count.checked_mul(d).ok_or("element count overflow")?;
    }
    if count > isize::MAX as usize / 4 {
        return Err("byte size overflow".into());
    }
    Ok((count, strides))
}
fn broadcast(a: &[usize], b: &[usize]) -> R<Vec<usize>> {
    let mut out = vec![];
    for axis in 0..a.len().max(b.len()) {
        let x = a.iter().rev().nth(axis).copied().unwrap_or(1);
        let y = b.iter().rev().nth(axis).copied().unwrap_or(1);
        out.push(if x == y || y == 1 {
            x
        } else if x == 1 {
            y
        } else {
            return Err(format!("axis -{}: {x} versus {y}", axis + 1));
        });
    }
    out.reverse();
    Ok(out)
}
impl CpuF32 {
    fn new(shape: &[usize], data: Vec<f32>) -> R<Self> {
        let (n, strides) = layout(shape)?;
        if n != data.len() {
            return Err("storage length mismatch".into());
        }
        Ok(Self {
            shape: shape.to_vec(),
            strides,
            storage: Rc::new(data),
        })
    }
    fn generate(shape: &[usize], f: impl Fn(&[usize]) -> R<f32>) -> R<Self> {
        let (n, strides) = layout(shape)?;
        let mut data = Vec::new();
        data.try_reserve_exact(n)
            .map_err(|_| "unable to allocate result")?;
        let mut index = vec![0; shape.len()];
        for k in 0..n {
            for i in 0..shape.len() {
                index[i] = k / strides[i] % shape[i];
            }
            data.push(f(&index)?);
        }
        Self::new(shape, data)
    }
    fn get(&self, index: &[usize]) -> R<f32> {
        if index.len() != self.shape.len() {
            return Err("rank mismatch".into());
        }
        let mut offset = 0usize;
        for (axis, &i) in index.iter().enumerate() {
            if i >= self.shape[axis] {
                return Err(format!("axis {axis} index {i} out of range"));
            }
            offset = offset
                .checked_add(i.checked_mul(self.strides[axis]).ok_or("stride overflow")?)
                .ok_or("offset overflow")?;
        }
        self.storage
            .get(offset)
            .copied()
            .ok_or("storage too short".into())
    }
    fn reshape(&self, shape: &[usize]) -> R<Self> {
        let (n, strides) = layout(shape)?;
        if n != self.storage.len() || self.strides != layout(&self.shape)?.1 {
            return Err("reshape requires contiguous equal length".into());
        }
        Ok(Self {
            shape: shape.to_vec(),
            strides,
            storage: self.storage.clone(),
        })
    }
    fn transpose(&self, a: usize, b: usize) -> R<Self> {
        if a.max(b) >= self.shape.len() {
            return Err("invalid axis".into());
        }
        let mut out = self.clone();
        out.shape.swap(a, b);
        out.strides.swap(a, b);
        Ok(out)
    }
    fn zip(&self, b: &Self, op: impl Fn(f32, f32) -> f32) -> R<Self> {
        let shape = broadcast(&self.shape, &b.shape)?;
        Self::generate(&shape, |index| {
            let read = |t: &Self| {
                let coords: Vec<_> = t
                    .shape
                    .iter()
                    .zip(&index[index.len() - t.shape.len()..])
                    .map(|(&d, &i)| if d == 1 { 0 } else { i })
                    .collect();
                t.get(&coords)
            };
            Ok(op(read(self)?, read(b)?))
        })
    }
    fn matmul(&self, b: &Self) -> R<Self> {
        let ([m, k], [l, n]) = (self.shape.as_slice(), b.shape.as_slice()) else {
            return Err("expected rank two".into());
        };
        if k != l {
            return Err(format!("left axis 1 ({k}) != right axis 0 ({l})"));
        }
        Self::generate(&[*m, *n], |ij| {
            let mut sum = 0.;
            for h in 0..*k {
                sum += self.get(&[ij[0], h])? * b.get(&[h, ij[1]])?;
            }
            Ok(sum)
        })
    }
    fn relu(&self) -> R<Self> {
        Self::generate(&self.shape, |i| {
            let x = self.get(i)?;
            Ok(if x < 0. { 0. } else { x })
        })
    }
    fn sum(&self) -> R<f32> {
        let flat = Self::generate(&self.shape, |i| self.get(i))?;
        Ok(flat.storage.iter().copied().fold(0., |a, b| a + b))
    }
    fn softmax(&self) -> R<Self> {
        let width = *self.shape.last().ok_or("expected non-scalar")?;
        if width == 0 {
            return Err("empty normalization axis".into());
        }
        let mut out = Self::generate(&self.shape, |i| self.get(i))?;
        for row in Rc::get_mut(&mut out.storage).unwrap().chunks_mut(width) {
            if row.iter().any(|x| !x.is_finite()) {
                return Err("nonfinite input".into());
            }
            let max = row.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            for x in row.iter_mut() {
                *x = (*x - max).exp();
            }
            let norm: f32 = row.iter().sum();
            for x in row {
                *x /= norm;
            }
        }
        Ok(out)
    }
}
#[test]
fn linear() -> R<()> {
    let x = CpuF32::new(&[2, 3], vec![1., 2., 3., 4., 5., 6.])?;
    let w = CpuF32::new(&[3, 4], vec![1.; 12])?;
    let logits = x.matmul(&w)?;
    assert_eq!(logits.shape, [2, 4]);
    let bias = CpuF32::new(&[4], vec![-7., 1., 2., 3.])?;
    let y = logits.zip(&bias, |x, b| x + b)?.relu()?;
    assert_eq!(y.storage.as_slice(), [0., 7., 8., 9., 8., 16., 17., 18.]);
    assert_eq!(y.sum()?, 83.);
    let bad = w.reshape(&[2, 6])?;
    assert_eq!(
        x.matmul(&bad).unwrap_err(),
        "left axis 1 (3) != right axis 0 (2)"
    );
    assert!(x.matmul(&CpuF32::new(&[2, 4], vec![1.; 8])?).is_err());
    Ok(())
}
#[test]
fn bounds() -> R<()> {
    let t = CpuF32::new(&[2, 3], vec![1., 2., 3., 4., 5., 6.])?;
    let v = t.transpose(0, 1)?;
    assert!(Rc::ptr_eq(&t.storage, &v.storage));
    assert_eq!(v.get(&[1, 0])?, 2.);
    assert_eq!(v.get(&[1, 1])?, 5.);
    assert!(v.get(&[3, 1]).is_err());
    assert!(v.reshape(&[6]).is_err());
    assert!(layout(&[usize::MAX, 2]).is_err());
    assert!(layout(&[isize::MAX as usize]).is_err());
    assert!(broadcast(&[2, 3], &[2]).is_err());
    assert_eq!(broadcast(&[2, 0, 3], &[1, 3])?, [2, 0, 3]);
    let empty = CpuF32::new(&[2, 0], vec![])?;
    assert_eq!(empty.sum()?, 0.);
    assert!(empty.get(&[0, 0]).is_err());
    assert!(empty.softmax().is_err());
    let y = CpuF32::new(&[2, 2], vec![10000., 10000., -9999., -10000.])?.softmax()?;
    assert_eq!(y.get(&[0, 0])?, 0.5);
    assert!((y.get(&[1, 0])? - 0.7310586).abs() < 1e-6);
    Ok(())
}
