fn main() {
    let x: Vec<i32> = (0..21).map(|i| i % 7 - 3).collect();
    // Store x as a=x+3. Then x*y = a*b - 3*(a+b) + 9.
    // Both sides of the comparison fit comfortably in u32.
    println!(
        "fn dense(a: u32,b: u32,c: u32,d: u32,e: u32) -> u32 {{
    let positive = a*c + b*d + e + 15;
    let negative = 3*(a+b+c+d);
    if positive > negative {{ positive - negative }} else {{ 0 }}
}}"
    );
    let mut sum = 0;
    for i in 0..15 {
        let r = i / 5;
        let col = i % 5;
        let [a, b, c, d, e] = [x[2 * r], x[2 * r + 1], x[6 + col], x[11 + col], x[16 + col]];
        let expected = (a * c + b * d + e).max(0);
        sum += expected;
        println!(
            "fn y{i}() -> u32 {{ dense({}, {}, {}, {}, {}) }}",
            a + 3,
            b + 3,
            c + 3,
            d + 3,
            e + 3
        );
        println!("proof output{i}() {{ y{i}() == {expected} }}");
    }
    println!(
        "fn main() -> u32 {{ {} }}",
        (0..15)
            .map(|i| format!("y{i}()"))
            .collect::<Vec<_>>()
            .join(" + ")
    );
    eprintln!("{sum}");
}
