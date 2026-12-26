# Separate empty String views from byte dereference permissions

Run `checks/bah-26/run` from the repository root.

Rust permits an empty string with capacity zero to carry a non-null
aligned dangling byte pointer. A zero-length slice still needs a
non-null aligned base. Length zero neither establishes nor refutes
allocation ownership. In particular, clearing a reserved string leaves
storage that must later be released.

For byte elements, alignment is one. The model assumes the String
invariants of an initialized UTF-8 prefix and a live allocation whenever
capacity is positive. It derives the allocation and range obligations of
every indexed read and the representability of the one-past pointer.
A zero-capacity view and a reserved empty view are both feasible.
The final negative control incorrectly admits reading at index length,
including on a dangling empty base.

The runtime probe checks pointer identity within each live borrow,
without dereferencing raw pointers or assuming a sentinel address.
UTF-8 validity and allocation identity remain Rust contracts. No claim
is made about reading uninitialized capacity or native pointer metadata.

## Evidence boundary

[BAH-26](https://linear.app/bahdahshin/issue/BAH-26) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
