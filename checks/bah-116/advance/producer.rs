fn main() {
    let args: Vec<_> = std::env::args().collect();
    let words: Vec<u32> = (0..262).map(|i| u32::MAX - i * 97).collect();
    let pack = |v: &[u32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    match args[1].as_str() {
        "produce" => std::fs::write(&args[2], pack(&words)).unwrap(),
        "check" => {
            let actual = std::fs::read(&args[2]).unwrap();
            let expected: Vec<_> = (0..131)
                .map(|i| words[i].wrapping_add(words[i + 131]))
                .collect();
            assert_eq!(actual, pack(&expected));
            println!("131 synchronized output lanes matched");
        }
        _ => panic!("mode"),
    }
}
