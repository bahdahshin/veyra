# Verify the Global allocator field layout in emitted Rust metadata

Run `checks/bah-27/run` from the repository root.

The probe instantiates Vec<u8>::clone on the pinned x86-64 GNU/Linux
toolchain. Its unoptimized LLVM debug metadata exposes the private
type graph. The checker walks the member edges by metadata identity,
rather than assuming stable metadata numbers. It checks the dimensions
in bits, including alignment, of Vec, RawVec, RawVecInner and Global.
It also checks the pointer, capacity and length field offsets. LLVM
omits zero-valued size and offset attributes.

The derived field address is the vector base plus 16 bytes, also the
observed length address. The allocator occupies the half-open interval
[16,16), disjoint from the live length word [16,24). Its alignment is
one byte. These facts allow formation of a field address from a valid
owner. They never authorize reading any bytes as allocator state.
The negative control changes just the allocator member to one byte
while keeping the enclosing structure unchanged.

The argument assumes faithful compiler metadata for this instantiation.
The layout is not a public ABI guarantee. A release codegen trace, clone
behavior and the bridge from Rust values to machine memory need separate
evidence.

## Evidence boundary

[BAH-27](https://linear.app/bahdahshin/issue/BAH-27) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
