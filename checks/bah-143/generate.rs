fn main() -> Result<(), String> {
    let n = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|n| (1..=256).contains(n))
        .ok_or("expected width 1..256")?;
    let list = |f: &dyn Fn(usize) -> String| (0..n).map(f).collect::<Vec<_>>().join(",");
    if std::env::args().nth(2).is_some() {
        println!("fn inc(x:u8)->u8{{x+1u8}} fn twice(x:u8)->u8{{x*2u8}} fn both(x:u8)->u8{{twice(inc(x))}}");
        println!(
            "fn main()->u32{{if get(map{n}(inc,[{}]),{})==42u8{{42}}else{{0}}}}",
            list(&|_| "41u8".into()),
            n - 1
        );
        println!("proof scalar(x:u8){{inc(x)-1u8==x}}");
        if n <= 9 {
            println!("proof fusion(x:u8){{let a=[{}]; let l=map{n}(twice,map{n}(inc,a)); let r=map{n}(both,a); {} }}",
list(&|i|format!("x+{i}u8")),(0..n).map(|i|format!("get(l,{i})==get(r,{i})")).collect::<Vec<_>>().join(" && "));
            println!(
                "proof parse_digits(){{decimal{n}([{}])=={} && decimal{n}([{}])==4294967295}}",
                list(&|_| "57u8".into()),
                "9".repeat(n),
                list(&|_| "58u8".into())
            );
        }
        return Ok(());
    }
    println!(
        "fn map{n}(f:fn(u8)->u8,b:[u8;{n}])->[u8;{n}]{{[{}]}}",
        list(&|i| format!("f(get(b,{i}))"))
    );
    if n <= 9 {
        println!(
            "fn digit{n}(x:u8)->u32{{{}4294967295{}}}",
            (0..10)
                .map(|i| format!("if x=={}u8{{{i}}}else{{", 48 + i))
                .collect::<String>(),
            "}".repeat(10)
        );
        println!("fn decimal{n}(b:[u8;{n}])->u32{{");
        for i in 0..n {
            println!("let d{i}=digit{n}(get(b,{i}));")
        }
        println!(
            "if {}{{4294967295}}else{{{}}}}}",
            (0..n)
                .map(|i| format!("d{i}>9"))
                .collect::<Vec<_>>()
                .join(" || "),
            (0..n)
                .map(|i| format!("d{i}*{}", 10usize.pow((n - 1 - i) as u32)))
                .collect::<Vec<_>>()
                .join("+")
        );
    }
    Ok(())
}
