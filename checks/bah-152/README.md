# Require x86 bare-metal code generation and ABI checks in CI

Install the pinned x86_64-unknown-none target in a dedicated job. Check the no_std consumer and host profiles, link the integer-only target to the startup code and retain compiler options, sections, ABI, exports and stack limits. Reject unknown ABI versions and feature combinations before invoking the linker.

The profile has no floating-point or SIMD contract. It requires SysV 16-byte stack alignment at each call, a reserved 16 KiB stack, no red zone and a nonreturning trap. The linked image must have no undefined symbols. Linker assertions constrain placement, not peak stack consumption.

Run `./dev build --offline --locked` and `checks/bah-152/run` from the repository root with the pinned toolchain on PATH.
