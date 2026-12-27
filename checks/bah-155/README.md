# Boot the BIOS fixture in CI and require rejection of a damaged stack canary

Build the real no_std payload on the pinned x86_64-unknown-none target and boot under QEMU TCG in CI. Record the debug-port trace and exit status for both a passing disk and a disk with a deliberately bad stack canary. BSCT means entry, aligned stack and cleared BSS, computation 42, then the expected trap at 8:38 with an intact canary. BSC with status 35 is the negative control.

This kernel profile accepts pure integer functions with explicit startup, no heap, no red zone and a nonreturning trap. It assumes the fixed sector layout, a single processor and masked interrupts. Interrupt handlers, DMA, physical hardware, full stack bounds and proofs of platform setup are still outside scope.

Run `./dev build --offline --locked` and `checks/bah-155/run` from the repository root with the pinned toolchain on PATH.
