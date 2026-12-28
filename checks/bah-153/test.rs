include!(concat!(env!("ROOT"), "/checks/bah-107/model.rs"));
fn dense(text: &str) -> R<Vec<f32>> {
    let file = std::env::temp_dir().join(format!("dense-{}", std::process::id()));
    std::fs::write(&file, text).unwrap();
    let result = std::process::Command::new("target/debug/veyra")
        .arg("dense")
        .arg(&file)
        .output()
        .unwrap();
    std::fs::remove_file(file).unwrap();
    if !result.status.success() {
        assert!(result.stdout.is_empty());
        return Err(String::from_utf8(result.stderr).unwrap());
    }
    Ok(String::from_utf8(result.stdout)
        .unwrap()
        .split_whitespace()
        .skip(4)
        .map(|x| x.parse().unwrap())
        .collect())
}
#[test]
fn cli() -> R<()> {
    let ok = include_str!("example.dense");
    let x = CpuF32::new(&[2, 3], (1..=6).map(|x| x as f32).collect())?;
    let weights = CpuF32::new(&[3, 4], vec![1., 2., 3., 4.].repeat(3))?;
    let y = x
        .matmul(&weights)?
        .zip(&CpuF32::new(&[4], vec![-7.; 4])?, |x, b| x + b)?
        .relu()?;
    assert_eq!(dense(ok)?, *y.storage);
    assert!(dense(&ok.replace("cpu 2 3", "cpu 0 3"))?.is_empty());
    assert_eq!(
        dense("x f32 cpu 2 0 0 1\nweights f32 cpu 0 1 1 1\nbias f32 cpu 1 1 0 0 0.5")?,
        [0.5, 0.5]
    );
    for (bad, err) in [
        ("cpu 3 4", "cpu 2 4"),
        ("cpu 2 3", "gpu 2 3"),
        ("f32", "i32"),
        ("2 3 4 1", "2 3 9 1"),
        ("2 3 4 1", "18446744073709551615 3 4 1"),
        ("-7", "NaN"),
    ] {
        let message = dense(&ok.replacen(bad, err, 1)).unwrap_err();
        if bad == "cpu 3 4" {
            assert!(message.contains("line 1 x axis 1 (3) != line 2 weights axis 0 (2)"));
        }
    }
    Ok(())
}
