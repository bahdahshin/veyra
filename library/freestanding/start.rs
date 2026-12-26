// Example Linux x86-64 embedding, linked without the host runtime.
#![no_std]
#![no_main]

core::arch::global_asm!(".global _start\n_start:\n and rsp, -16\n call arena_entry");

extern "C" {
    fn vy_fn_arena_reserve(cursor: u32, size: u32, capacity: u32) -> u32;
}

fn exit(status: u64) -> ! {
    // Linux x86-64 SYS_exit for this single-threaded example.
    unsafe { core::arch::asm!("syscall", in("rax") 60u64, in("rdi") status, options(noreturn)) }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    exit(99)
}

#[no_mangle]
pub extern "C" fn veyra_trap(_: u32, _: u32) -> ! {
    exit(77)
}

#[no_mangle]
pub extern "C" fn arena_entry() -> ! {
    // The linked object exports this exact scalar ABI. Check a small
    // complete domain against independently widened host arithmetic.
    for capacity in 0u32..=32 {
        for cursor in 0u32..=33 {
            for size in 0u32..=33 {
                let end = ((cursor as u64 + 3) & !3) + size as u64;
                let want = if size > 0 && end <= capacity as u64 {
                    end as u32
                } else {
                    0
                };
                let got = unsafe { vy_fn_arena_reserve(cursor, size, capacity) };
                if got != want {
                    exit(1)
                }
            }
        }
    }
    exit(0)
}
