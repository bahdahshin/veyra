#![no_std]
use core::arch::global_asm;
global_asm!(
    r#"
.section .entry,"ax"
.global _start, veyra_trap, stop
_start:
    cli
    cld
    lea rsp, [rip + stack_top]
    lea rdi, [rip + bss_start]
    lea rcx, [rip + stack_bottom]
    sub rcx, rdi
    xor eax,eax
    rep stosb
    call vy_fn_kernel_value
    mov [rip + result], eax
    cmp eax, 42
    jne failed
    mov edi, 1
    xor esi, esi
    call vy_fn_divide
failed:
    mov dword ptr [rip + trapped], 2
    jmp stop
veyra_trap:
    mov [rip + site], edi
    mov [rip + site + 4], esi
    mov dword ptr [rip + trapped], 1
stop:
    hlt
    jmp stop
.section .bss
.global result, trapped, site
.balign 8
site: .skip 8
result: .skip 4
trapped: .skip 4
"#
);
