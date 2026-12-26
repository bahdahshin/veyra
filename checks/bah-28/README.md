# Check the actual zero-byte allocator clone in Vec lowering

Run `checks/bah-28/run` from the repository root.

The standard library probe forces the default Vec<u8> clone to be
instantiated with the pinned compiler in unoptimized mode. The driver
checks three facts in the same emitted module.

1. The vector clone projects the allocator pointer at offset 16.
2. It passes that exact operand to the unique Global clone definition.
3. The entire callee body is one entry label and a void return.

In the fragment with only this return instruction, the transition
consumes no memory permissions, changes no byte, produces no scalar
payload and cannot unwind. In particular the field address may coincide
with the length word without permitting a byte read of that word through
the allocator pointer. This assumes a valid shared reference, an inhabited
zero-sized Global value and the semantics of the LLVM return instruction.
A mutation inserting one byte read must be rejected, as must a shifted
field projection.

This argument is restricted to the allocator subcall. The later backing
buffer allocation, byte copy, source cleanup, linking and optimized
instantiations require their own contracts.

## Evidence boundary

[BAH-28](https://linear.app/bahdahshin/issue/BAH-28) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
