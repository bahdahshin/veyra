#![crate_type = "lib"]
// Force the concrete standard-library instantiation without relying on
// an unstable allocator API.
#[no_mangle]
pub fn clone_bytes(input: &Vec<u8>) -> Vec<u8> {
    input.clone()
}
