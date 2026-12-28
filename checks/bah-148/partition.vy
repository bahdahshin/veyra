fn active(i:u8)->bool { i < 255u8 }
fn remaining(i:u8)->u8 { 255u8 - i }
fn successor(i:u8)->u8 { i + 1u8 }
fn left(i:u8, split:u8)->bool { active(i) && i < split }
fn right(i:u8, split:u8)->bool { active(i) && i >= split }
proof base(){remaining(0u8) == 255u8 && remaining(255u8) == 0u8}
proof step(i:u8){
    !active(i) || (successor(i) > i && remaining(successor(i)) < remaining(i))
}
proof partition(i:u8, split:u8){
    let a = left(i, split);
    let b = right(i, split);
    (a || b) == active(i) && !(a && b)
}
