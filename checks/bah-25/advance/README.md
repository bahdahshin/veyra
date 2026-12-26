# Exercise actual parser reborrows through vector moves and sticky EOF

Compile the production parser with a private test entry point. Check token pointer identity against the owning slice before each pop, move the parser between accesses, mutate and retain every returned clone, then verify all original strings after the moves. A compile-fail variant keeps a peek loan live across pop and requires Rust error E0502.

This tests the source-level borrowing contract for selected allocations. It does not infer provenance from address equality. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-25/advance/run`.
