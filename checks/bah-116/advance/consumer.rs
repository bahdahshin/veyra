#[allow(dead_code)]
mod device {
    include!(concat!(env!("BASE"), "/checks/bah-109/driver.rs"));
    #[cfg(not(test))]
    pub fn add(input: &[u32]) -> Result<Vec<u32>, String> {
        if !admits(include_str!(concat!(
            env!("BASE"),
            "/checks/bah-109/add.vy"
        ))) {
            return Err("unsupported add kernel".into());
        }
        cuda::execute("add", input)
    }
}
fn unpack(data: &[u8]) -> Result<Vec<u32>, String> {
    if data.len() != 1048 {
        return Err("expected two packed u32[131] tensors".into());
    }
    Ok(data
        .chunks_exact(4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
        .collect())
}
#[test]
fn envelope() {
    let input = std::fs::read(std::env::var("TENSOR").unwrap()).unwrap();
    let words = unpack(&input).unwrap();
    assert_eq!(words[261], u32::MAX - 261 * 97);
    assert!(unpack(&input[..1047]).is_err());
    assert!(unpack(&[0; 1049]).is_err());
}
#[cfg(not(test))]
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let input = unpack(&std::fs::read(&args[1]).map_err(|e| e.to_string())?)?;
    let output = device::add(&input)?;
    std::fs::write(
        &args[2],
        output
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .map_err(|e| e.to_string())
}
