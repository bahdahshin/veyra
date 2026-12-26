fn main() {
    let mut w = 19.0f64;
    let loss = |v: f64| ((v - 1.).powi(2) + (v - 5.).powi(2)) / 2.;
    let before = loss(w);
    for _ in 0..4 {
        w -= 0.25 * ((w - 1.) + (w - 5.));
    }
    let saved = std::fs::read_to_string(std::env::args().nth(1).unwrap())
        .unwrap()
        .trim()
        .parse::<u32>()
        .unwrap();
    assert_eq!(saved as f64, w);
    eprintln!("loss {} -> {}", before, loss(w));
    println!("fn predict(x:u32)->u32{{ {saved} * x }}");
    for x in [0, 1, 2, 17] {
        println!("proof restored{x}(){{predict({x})=={}}}", w * x as f64)
    }
}
