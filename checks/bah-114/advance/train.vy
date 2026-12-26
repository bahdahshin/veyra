fn loss(w: u32) -> u32 {
    let first = w - 1;
    let second = w - 5;
    (first * first + second * second) / 2
}

fn step(w: u32) -> u32 { w - (2 * (w - 3)) / 4 }

fn train() -> u32 { step(step(step(step(19)))) }

proof descent() {
    let a = step(19);
    let b = step(a);
    let c = step(b);
    let d = step(c);
    loss(19) > loss(a) && loss(a) > loss(b) && loss(b) > loss(c) && loss(c) > loss(d) && d == 4
}

fn main() -> u32 { train() }
