proof safe_step(i:u8, split:u8){
    let a = left(i, split);
    let b = right(i, split);
    !active(i) || (a != b && remaining(successor(i)) < remaining(i)
        && 1u8 / remaining(i) <= 1u8)
}
