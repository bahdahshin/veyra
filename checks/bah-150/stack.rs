use std::arch::global_asm;

// Enter with RSP = 8 mod 16. Preserve the original stack in a callee-saved
// register. Each generated call site receives a 16-byte aligned stack.
global_asm!(r#"
.global measure
measure:
    push r12
    mov r12, rsp
    mov rsp, rdi
    mov rdi, rdx
    call vy_fn_apply
    mov rsp, r12
    pop r12
    ret

.global small
small:
    sub rsp, 24
    call leaf
    add rsp, 24
    ret

.global large
large:
    sub rsp, 1048
    call leaf
    add rsp, 1048
    ret

leaf:
    sub rsp, 40
    mov byte ptr [rsp], 0
    lea eax, [rdi+1]
    add rsp, 40
    ret
"#);

type Callback = unsafe extern "C" fn(u8) -> u8;
extern "C" {
    fn measure(top: *mut u8, value: u8, callback: Callback) -> u8;
    fn small(x: u8) -> u8;
    fn large(x: u8) -> u8;
}

#[no_mangle]
pub extern "C" fn veyra_trap(_: u32, _: u32) -> ! {
    std::process::abort()
}

#[repr(align(16))]
struct Stack([u8; 65536]);

fn depth(callback: Callback) -> usize {
    let mut stack = Box::new(Stack([0; 65536]));
    let mut peak = 0;
    for byte in 0..=255u8 {
        stack.0.fill(0xa5);
        let top = stack.0.as_mut_ptr().wrapping_add(stack.0.len());
        assert_eq!(top.addr() % 16, 0);
        // SAFETY: the private aligned allocation is live and exclusively
        // accessible to the fixed, nonunwinding assembly call chain.
        assert_eq!(unsafe { measure(top, byte, callback) }, byte.wrapping_add(1));
        let first = stack.0.iter().position(|&x| x != 0xa5).unwrap();
        assert!(first >= 4096);
        peak = peak.max(stack.0.len() - first);
    }
    peak
}

fn main() {
    let baseline = depth(small);
    let enlarged = depth(large);
    println!("inputs=256 small-frame={baseline} enlarged-frame={enlarged}");
    assert_eq!(enlarged - baseline, 1024);
    let regression = |bytes| bytes > baseline + 16;
    assert!(!regression(depth(small)));
    assert!(regression(enlarged));
}
