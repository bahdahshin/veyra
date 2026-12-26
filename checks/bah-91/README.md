# Check proof erasure, purity and trap preservation

The tests compare complete generated Rust for checked programs with and without proof-only bindings, buffer types and calls. Blank lines keep ordinary source coordinates identical. Both emission modes must retain the bounds guard. The replay and low-budget tests exercise the distinction between a true implication and a trap, reject an attempt to reuse an earlier check and reject printing even inside skipped expressions.

Use the following policy for later extensions. A checked claim belongs to a specific immutable source snapshot. Mutating a reachable place invalidates claims reading that place unless a checked transition re-establishes them. Unknown writes invalidate all potentially aliased claims. Foreign, unsafe and nonterminating operations remain unavailable in proofs, including transitively. Admit no foreign postcondition as an axiom. Exhaustion is unresolved. Keep all runtime checks unless a future checker binds a totality and safety argument to the exact operation, path, input domain and emitted program. The current backend does no proof-directed elimination. These are regressions and design constraints, not a universal theorem about generated machine code.

From the repository root, run `./dev build --offline --locked` then `checks/bah-91/run` with the pinned Rust toolchain on PATH.
