# Check sticky EOF and repeated increments across all four release frames

Run the existing instruction checker on the unremapped release archive, including the three inlined increments. Prove a two-step invariant for every unsigned 64-bit cursor and length satisfying the entry check. A weakened non-strict write guard must admit a counterexample.

Assumes the register and memory interpretation and normal return from clone. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-23/advance/run`.
