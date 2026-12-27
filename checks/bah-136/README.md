# Pin object bytes and linker targets across callback, copy and trap paths

Bind emitted Rust to the CLI object by an independent compilation with the same flags. Pin the three x86-64 instruction streams and relocation targets, inject changed code and a redirected trap, then link and exercise each entry. Assumes rustc, GNU binutils, linker, Linux SysV ABI, non-overlapping memcpy and a nonreturning trap. The instruction argument covers these templates and leaves other programs, callback correctness and general decoder verification open.

Run `./dev build --offline --locked` followed by `checks/bah-136/run` from the repository root with the pinned tools on PATH.
