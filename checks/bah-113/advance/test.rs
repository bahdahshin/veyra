include!(concat!(env!("BASE"), "/checks/bah-107/model.rs"));
#[derive(Clone, Copy)]
struct Matrix {
    shape: [usize; 2],
    dtype: &'static str,
    device: &'static str,
}
fn infer(x: Matrix, w: Matrix, bias: usize) -> R<Matrix> {
    for matrix in [x, w] {
        if (matrix.dtype, matrix.device) != ("f32", "cpu") {
            return Err("expected f32 on cpu".into());
        }
        layout(&matrix.shape)?;
    }
    let [m, k] = x.shape;
    let [q, n] = w.shape;
    if k != q {
        return Err(format!("x axis 1 ({k}) must match weights axis 0 ({q})"));
    }
    if bias != n {
        return Err("bias length must equal output columns".into());
    }
    layout(&[m, n])?;
    Ok(Matrix { shape: [m, n], ..x })
}
#[test]
fn compile_dense() -> R<()> {
    let cpu = |shape| Matrix {
        shape,
        dtype: "f32",
        device: "cpu",
    };
    let x = cpu([2, 3]);
    let w = cpu([3, 4]);
    assert_eq!(
        infer(x, cpu([2, 4]), 4).err().unwrap(),
        "x axis 1 (3) must match weights axis 0 (2)"
    );
    assert!(infer(x, w, 2).is_err());
    assert!(infer(x, Matrix { device: "gpu", ..w }, 4).is_err());
    assert!(infer(cpu([usize::MAX, 0]), cpu([0, 4]), 4).is_err());
    assert_eq!(infer(cpu([0, 3]), w, 4)?.shape, [0, 4]);
    let [rows, cols] = infer(x, w, 4)?.shape;
    let a = CpuF32::new(&x.shape, (1..=6).map(|v| v as f32).collect())?;
    let b = CpuF32::new(&w.shape, (0..12).map(|v| (v % 4 + 1) as f32).collect())?;
    let y = a
        .matmul(&b)?
        .zip(&CpuF32::new(&[4], vec![-7.; 4])?, |u, v| u + v)?
        .relu()?;
    let mut src = String::from("fn activate(v:u32)->u32{if v>7{v-7}else{0}}\n");
    for i in 0..rows {
        for j in 0..cols {
            let mut terms = vec![];
            for h in 0..3 {
                terms.push(format!("{} * {}", a.get(&[i, h])?, b.get(&[h, j])?))
            }
            src += &format!(
                "proof y{i}_{j}(){{activate({})=={}}}\n",
                terms.join(" + "),
                y.get(&[i, j])?
            );
        }
    }
    assert_eq!(
        veyra::Program::load(&src)
            .map_err(|e| e.to_string())?
            .reports
            .len(),
        8
    );
    std::fs::write(std::env::var("DENSE").unwrap(), src).unwrap();
    Ok(())
}
