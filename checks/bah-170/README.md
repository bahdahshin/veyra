# Callback result indexed by the original argument

Assume the callback accepts and returns valid by-value buffers of the
declared length and respects the SysV contract. The checked function
binds the callback and both arguments before calling it once. Its result
is a fresh immutable buffer. The guard uses the same immutable index as
the read. On failure the trap must diverge. On success guard.smt2 rules
out an out-of-range 64-bit payload offset for every source index.
This relates one template family to a bit-vector lemma by inspection.
No general Rust, ABI or code generator correctness claim follows.
