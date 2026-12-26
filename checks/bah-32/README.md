# Check concrete byte-slice clone lowering and copy postconditions

Run `checks/bah-32/run` from the repository root.

The probe forces Vec<u8>::clone and the byte specialization of to_vec
into one LLVM module. The driver checks, in emitted order, the request
for length elements of size and alignment one, zero initial length,
nonempty test, byte-count calculation, destination-first memcpy and
publication of the requested length. It rejects a swapped argument
order. These are syntactic landmarks, not a control-flow proof.

The SMT model assumes the contracts of successful allocation and
nonoverlapping memcpy. For positive lengths the new capacity covers
the request and the allocation is fresh. For zero length the source
and destination can have equal dangling addresses and no copy occurs.
For an arbitrary observation byte the copy's frame condition preserves
all bytes outside the destination. The model checks every initialized
output byte against the corresponding input, every source byte against
its pre-state, and the post-copy length against capacity. A one-byte
short copy must leave a detectable discrepancy.

This applies to successful return. Allocator failure, the implementation
of memcpy, pointer provenance, compiler optimizations and a connection
to a particular linked String::clone remain separate obligations.

## Evidence boundary

[BAH-32](https://linear.app/bahdahshin/issue/BAH-32) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
