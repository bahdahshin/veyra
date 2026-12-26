# Replay countdown and split ownership lemmas against a partitioned caller

Compose reusable predicates with a caller partitioning a buffer. Check the empty base, induction step, decrease, exclusive writes and division. Require counterexamples for three broken callers.

Run `./dev build --offline --locked` then `checks/bah-125/advance/run` from the repository root with pinned Rust tools on PATH.

Local Z3 checks unbounded integers. The invariant is conservation of processed plus pending entries. The model assumes an exclusive contiguous allocation and exact integer lowering. Production module imports and Rust alias semantics remain open.
