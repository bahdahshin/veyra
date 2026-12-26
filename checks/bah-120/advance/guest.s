.section .entry,"ax"
.global _start,veyra_trap
_start:
    cli
    cld
    mov $66,%al
    out %al,$0xe9
    lea stack_top(%rip),%rsp
    test $15,%rsp
    jnz fail
    cmpl $-1,bss_start(%rip)
    jne fail
    lea bss_start(%rip),%rdi
    lea stack_bottom(%rip),%rcx
    sub %rdi,%rcx
    xor %eax,%eax
    rep stosb
    cmpl $0,bss_start(%rip)
    jne fail
    movl $0x1234,stack_bottom(%rip)
    mov $83,%al
    out %al,$0xe9
    call vy_fn_kernel_value
    cmp $42,%eax
    jne fail
    mov $67,%al
    out %al,$0xe9
    mov $1,%edi
    xor %esi,%esi
    call vy_fn_divide
fail:
    mov $17,%eax
    out %eax,$0xf4
    hlt
    jmp fail
veyra_trap:
    cmp $8,%edi
    jne fail
    cmp $38,%esi
    jne fail
    cmp $stack_bottom,%rsp
    jbe fail
    cmp $stack_top,%rsp
    jae fail
    cmpl $0x1234,stack_bottom(%rip)
    jne fail
    mov $84,%al
    out %al,$0xe9
    mov $16,%eax
    out %eax,$0xf4
    hlt
    jmp fail
.section .bss
.skip 16
.section .note.GNU-stack,"",@progbits
