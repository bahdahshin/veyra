# Exercise freestanding callback entry and nonreturning traps on a private stack

Link a minimal static Linux entry stub against the generated example. Switch to a dedicated 16 KiB stack, check callback alignment, wrapping return and a callee-saved register, then require exact divide trap coordinates and the low stack sentinel. A second link deliberately misaligns the callback entry.

Linux provides loading and the exit syscall. A sentinel cannot establish maximum stack depth or interrupt safety.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-97/advance/run`.
