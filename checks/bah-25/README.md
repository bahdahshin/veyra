# Model token loan release before exclusive cursor mutation

Run `checks/bah-25/run` from the repository root.

The [existing pop model](../../proofs/pop.smt2) checks placement and
provenance-preserving arithmetic. This check adds an explicit permission
schedule. Times are instruction offsets in hex in the normal pop frame.
A call is one summarized event. Its internal reads finish on normal
return. The shared receiver and derived token loan last through the
final source load at +37 and end before +3d. The index write at +4b
requires resumed exclusive access on the taken store path.

A token access must carry the original allocation identity and be in
the selected element, even at an address shared by another abstract
pointer. Each clone byte and trailing metadata byte has a read witness.
The model admits all valid allocation sizes and selections. It searches
for an invalid read or write, then checks two negative controls. Forging
the origin at the same address must lose read access. Extending the loan
through the cursor store must lose write access.

The end of the loan relies on String::clone retaining no borrowed source
bytes, the result owning fresh storage and the saved receiver remaining
exclusive. This is a scoped permission argument. It assumes a valid
input borrow and the compiler's reborrow interpretation, and does not
implement all Rust aliasing rules.

## Evidence boundary

[BAH-25](https://linear.app/bahdahshin/issue/BAH-25) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
