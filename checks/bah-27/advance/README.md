# Validate Global field metadata under three optimized clone profiles

Check both optimized LLVM layout metadata and concrete Vec size and alignment for speed and size optimized builds. Require the production field checker to reject moved allocator fields and increased allocator alignment in every profile.

This reads rustc debug metadata and assumes the reported field layout describes the object. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-27/advance/run`.
