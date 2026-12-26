# Check expect cleanup paths and token ownership on unwind

Run `checks/bah-33/run` from the repository root.

The driver checks the [recorded expect helper](../../proofs/callers.x86_64).
On diagnostic return the capacity test at +146 skips the release at
+155 for zero capacity. On the landing pad +1ac likewise gates +1bb
before resuming the unwind at +1c4. Both paths use the capacity at
rsp+8, pointer at rsp+16 and byte alignment one. The success path at
+15d transfers ownership to the caller instead of cleaning up locally.

The solver models these three disjoint exits after a completed clone.
For arbitrary capacity and length, a positive-capacity allocation has
one release obligation, discharged locally or transferred, including
for a reserved but empty string. The release target differs from the
source. A mutant using length as the drop flag must leak such a string.
Assume a deep clone, matching allocator and allocation layout, balanced
unwinding and correct route to the chosen exit. This does not establish
the panic tables, arbitrary nested cleanup or allocator internals.

The accompanying Rust experiment uses Veyra's actual Token and observes
ownership at the three exits in a separate caller with an injected
panic. The observation counts wrapper drops before field destruction.
It is a control experiment, not instrumentation of Parser::expect or a
measurement of allocator calls.

## Evidence boundary

[BAH-33](https://linear.app/bahdahshin/issue/BAH-33) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
