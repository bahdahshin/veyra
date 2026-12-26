.section .bss
.p2align 4
bottom: .skip 16384
top:
.text
.global _start,veyra_trap
_start:
    lea top(%rip), %rsp
    movb $0x51,bottom(%rip)
    mov $0x1234,%r12
    sub $SHIFT,%rsp
    lea callback(%rip),%rdi
    mov $255,%esi
    call vy_fn_apply
    test %al,%al
    jnz failed
    cmp $0x1234,%r12
    jne failed
    mov $1,%edi
    xor %esi,%esi
    call vy_fn_divide
failed:
    mov $12,%edi
exit:
    mov $60,%eax
    syscall
    ud2
callback:
    mov %rsp,%rax
    and $15,%eax
    cmp $8,%eax
    jne bad_align
    jmp vy_fn_increment
bad_align:
    mov $11,%edi
    jmp exit
veyra_trap:
    cmp $8,%edi
    jne failed
    cmp $38,%esi
    jne failed
    cmpb $0x51,bottom(%rip)
    jne failed
    xor %edi,%edi
    jmp exit
.section .note.GNU-stack,"",@progbits
