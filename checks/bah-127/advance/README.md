# Replay a compositional nested callback lowering with by-value buffers

The base p1 is a two-byte value. A wrapper binds the pure callback and one argument with the next distinct pair of names. Evaluate the inner term first, then dispatch once. By induction the result retains the two-byte type. The outer immutable temporaries v0 and v1 are disjoint from those pairs. The sole read uses index one after the diverging length guard. Reconstruct the serialized body for nesting depths one through 32, erase a proof and reject changed index and call wiring. Compile the deepest body. The argument assumes valid callbacks, Rust semantics and the C ABI. It does not generalize to arbitrary expressions.

From the repository root run `./dev build --offline --locked` then `checks/bah-127/advance/run` with the pinned Rust tools on PATH.
