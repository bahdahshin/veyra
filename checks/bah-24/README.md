# Justify the erased length assumption in optimized Parser::pop

Run `checks/bah-24/run` from the repository root.

The driver builds the locked library into an empty target directory,
extracts the unique optimized pop body and checks the unsigned bound
feeding llvm.assume against the actual length operand used by the index
test. It requires a 40-byte token stride and an inbounds GEP. An IR
change fails closed for review rather than accepting another assumption.

A valid Vec<Token> has length at most capacity. Rust's allocation limit
is isize::MAX bytes. Under those entry contracts, the SMT model derives
both the erased predicate and bounds for the selected initialized element
and next index. Crucially, the assumption being justified is absent
from the premises. The largest legal length is feasible. The last query
uses a bound smaller by one and must exhibit a counterexample.

This is an implication from valid Rust entry on the pinned 64-bit target.
It assumes rustc's representation and does not prove pointer provenance,
the semantic correctness of LLVM or validity of arbitrary callers.

## Evidence boundary

[BAH-24](https://linear.app/bahdahshin/issue/BAH-24) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
