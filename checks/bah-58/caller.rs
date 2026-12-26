extern "C" {fn vy_fn_select(x:u8)->u8;}
#[no_mangle]
pub extern "C" fn veyra_trap(_:u32,_:u32)->! {std::process::abort()}
fn main(){
    for n in 0..=255u8 {
        let want = 128u8.checked_div(n).unwrap_or(255);
        assert_eq!(unsafe {vy_fn_select(n)},want);
    }
}
