# Check erased allocator clone reads in optimized LLVM IR

Constrain the complete use list of the input Vec reference and both derived field addresses in the optimized clone wrapper. Only data and length loads are permitted. Mutants read a byte at the zero-sized field or pass its address to an opaque routine.

The offset at 16 is shared with the length field. This check relies on the Rust field layout and LLVM pointer semantics and does not validate arbitrary IR. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-28/advance/run`.
