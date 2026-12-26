# Check the native cursor increment against checked addition

Run `checks/bah-23/run` from the repository root.

The normal path of Parser::pop first compares the unsigned index with
the vector length. Between the successful check and the increment, the
index and length survive a call in callee-saved registers. Require those
saves, preservation by clone, a readable initialized token and a normal
return as specified by the [existing proof](../../proofs/pop.smt2).
Run `scripts/check-cursor` to reproduce the object containing these bytes.

The new bit-vector check uses the fixture's unsigned compare and branch
at 13/16 and increment, compare, branch and store at 43–4b (hex).
It zero-extends the index before adding to retain the overflow bit.
On the in-range edge, all 64-bit lengths and indices yield no carry and
the conditional store agrees with checked addition, including sticky EOF.
The first query forces an actual store path. The second searches for a
violation on either path. The third admits equality at the first check
and requires a carry witness, exposing the lost strict bound.

The fixture check guards the instruction sequence, not the correctness
of the decoder. The contract begins at the comparison and assumes the
intervening memory accesses are valid. Establishing valid execution from
process entry remains outside this lemma.

## Evidence boundary

[BAH-23](https://linear.app/bahdahshin/issue/BAH-23) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
