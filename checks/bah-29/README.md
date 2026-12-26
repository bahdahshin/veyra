# Check the UTF-8 boundary invariant for borrowed token views

Run `checks/bah-29/run` from the repository root.

Consider an initialized, unmodified sequence of Rust String bytes.
The checker recognizes UTF-8 using a boundary state, ordinary remaining
continuation counts, and four special lead-byte states. It rejects
overlong forms, surrogate encodings and values above U+10FFFF.

For every Unicode scalar, its Rust encoding returns to the boundary
exactly at the end. Conversely, enumerate the number of distinct paths
that first return after each length, counting all 256 possible bytes
on every transition. The counts match the scalar encodings by width.
The encoder is assumed injective (and checked by a round trip on every
scalar). After four bytes no valid incomplete first-scalar path remains.
Thus the accepted first-scalar language is exactly the encoding image.
Induction at each first return extends this result to concatenations,
including the empty sequence. Any interval with two ordered boundary
endpoints is itself valid UTF-8. A byte-identical clone preserves each
transition and each boundary.

This supplies the encoding premise for forming a str view. The checks
do not execute unchecked conversion or prove the allocation, lifetime,
aliasing and initialized-range premises. The compiler's source slicing
and escape handling are exercised separately by src/o1.rs. This lemma
assumes intact String contents and does not validate arbitrary casts.

## Evidence boundary

[BAH-29](https://linear.app/bahdahshin/issue/BAH-29) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
