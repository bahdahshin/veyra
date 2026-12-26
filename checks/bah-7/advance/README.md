# Check scoped branch environments and declaration order under permutation

Permute the declaration graph for a diamond of four functions. Compute valid topological orders independently. Check both local bindings for visibility, leakage, shadowing and type mismatches, including in a skipped branch. General soundness remains open.

From the repository root run `./dev build --offline --locked` then `checks/bah-7/advance/run` with the pinned Rust tools on PATH.
