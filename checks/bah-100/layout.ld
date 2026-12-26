ENTRY(_start)
PHDRS {
    code PT_LOAD FLAGS(5);
    ram PT_LOAD FLAGS(6);
}
SECTIONS {
    . = 0x200000;
    .text : { KEEP(*(.entry)) *(.text .text.*) *(.rodata .rodata.*) } :code
    . = ALIGN(4096);
    .data : { *(.data .data.*) *(.got .got.*) } :ram
    .bss (NOLOAD) : {
        bss_start = .;
        *(.bss .bss.* COMMON)
        . = ALIGN(16);
        stack_bottom = .;
        . += 16384;
        stack_top = .;
    } :ram
    /DISCARD/ : { *(.eh_frame*) *(.comment) *(.note*) }
    ASSERT(_start == 0x200000, "entry moved")
    ASSERT(stack_top % 16 == 0, "stack alignment")
    ASSERT(stack_top <= 0x210000, "profile exceeds reserved RAM")
}
