.code16
.global boot
boot:
    cli
    xor %ax,%ax
    mov %ax,%ds
    mov %ax,%es
    mov %ax,%ss
    mov $0x7c00,%sp
    # BIOS loads sector 2 from the boot drive DL.
    mov $0x8000,%bx
    mov $0x0201,%ax
    mov $2,%cx
    xor %dh,%dh
    sti
    int $0x13
    cli
    jc failed
    cld
    in $0x92,%al
    or $2,%al
    and $0xfe,%al
    out %al,$0x92
    # PML4, PDPT and PD identity-map the first 4 MiB.
    xor %eax,%eax
    mov $0x1000,%di
    mov $3072,%cx
    rep stosl
    movl $0x2003,0x1000
    movl $0x3003,0x2000
    movl $0x83,0x3000
    movl $0x200083,0x3008
    lgdt gdtr
    mov %cr4,%eax
    or $0x620,%eax
    mov %eax,%cr4
    mov $0x1000,%eax
    mov %eax,%cr3
    mov $0xc0000080,%ecx
    rdmsr
    or $0x100,%eax
    wrmsr
    mov %cr0,%eax
    and $0xfffffff3,%eax
    or $0x80000003,%eax
    mov %eax,%cr0
    ljmp $8,$start64
failed:
    hlt
    jmp failed
.balign 8
gdt:
    .quad 0,0x00af9a000000ffff,0x00cf92000000ffff
gdtr:
    .word 23
    .long gdt
.code64
start64:
    mov $16,%ax
    mov %ax,%ds
    mov %ax,%ss
    mov %ax,%es
    mov $0x8000,%esi
    mov $0x200000,%edi
    mov $64,%ecx
    rep movsq
    # A dirty first word prevents a vacuous BSS test.
    movl $-1,0x201000
    mov $0x200000,%eax
    jmp *%rax
.org 510
.word 0xaa55
