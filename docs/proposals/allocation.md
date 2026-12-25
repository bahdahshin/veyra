# Raw access and caller-owned allocation

[BAH-86](https://linear.app/bahdahshin/issue/BAH-86) proposes a future
systems profile. Veyra 0.0.2 exposes no raw pointers or heap API.
The [freestanding contract](../freestanding.md) stays unchanged.

## Keep allocation optional

Default to inline values, caller-provided buffers and bounded borrowed
slices. Require an explicit allocator parameter for any API that acquires
storage. There is no ambient global allocator, implicit growth or tracing
collector. A heap-free build rejects any reachable call requiring an
allocator unless the caller explicitly supplies an allowed region backed
by static or stack storage. Report allocation effects in signatures,
including through higher-order calls.

For example, a packet decoder may accept a borrowed input and an exclusive
output slice. It checks the decoded length against capacity before its
first write. It returns the initialized prefix length or a capacity error.
No allocation is needed and the caller retains both buffers. Do not turn
a capacity error into an implicit heap fallback.

## Pointer rules

Raw pointers are typed, nullable values carrying an allocation identity,
byte offset and access permission. Copying a pointer neither transfers
ownership nor extends a lifetime. Preserve provenance when deriving a
pointer from a borrow, narrowing a view, changing its pointee type or
offsetting it. Converting a pointer to an integer yields an address for
observation only. Defer integer-to-pointer reconstruction and provenance
across address spaces to separately specified platform interfaces.

* Permit equality and null checks. Equality of addresses never proves
  permission or a common allocation. Ordering and subtraction require
  the same live allocation. Use byte differences representable in isize.
* Checked offset multiplies a signed element displacement by the element
  size with mathematical precision, then checks the resulting offset in
  [0,size]. Reject null arithmetic, overflow and leaving the authorized
  range. Allow a one-past sentinel only for address computations.
* No safe dereference. Every load or store requires a live identity,
  range containment for the entire access, correct alignment and compatible
  permissions. Reads also require initialized bytes and a valid value of
  the requested type. Creation of a reference additionally establishes
  the promised lifetime and exclusivity. A raw pointer cannot revoke a loan.

## Allocation protocol

Use a unique non-Copy owner representing the allocator identity, a fresh
allocation identity, base, size, alignment and initialization state.
The allocator must outlive the owner. Accept positive sizes bounded by
the target's maximum object size and power-of-two alignments supported
by the allocator. Check element count times stride before allocation.
Represent an empty collection without an allocation.

| Operation | Success | Failure |
| --- | --- | --- |
| Allocate | Return aligned, disjoint uninitialized storage under a new identity | Return a layout or capacity error with no live owner |
| Resize with exclusive ownership and no loans | Consume the old identity, return a fresh one even at the same address, retain the prefix and its initialization bits | Return the original owner and error, preserving bytes, layout and identity |
| Release | After dropping live elements, consume the owner once through its originating allocator with its original storage layout | Reject an incompatible allocator, interior pointer or stale identity before release |

For typed collections, shrinking requires first removing or dropping
elements beyond the new bound. Only grow or shrink spare capacity with
the resize operation. The caller must use the returned owner on both
branches. Preserve the old alignment, reject zero-size resize and leave
new bytes unreadable until initialized. Use a separate owner for
copy-and-swap when an element type cannot be relocated directly.

On recoverable exit, destroy initialized elements in reverse construction
order, then release storage exactly once. An arena can defer physical
reclamation until reset, but logical release still ends validity. Reset
requires no live owners or loans. A terminal trap has no cleanup guarantee.

## Unsafe boundary and evidence

Put raw accesses, foreign ownership adoption and allocator implementations
behind explicit unsafe declarations. Require a local justification for
each unsafe operation, even inside such a declaration. List required
preconditions, effects, postconditions and which invariants the safe
wrapper restores. Reject an unsafe call without an explicit boundary.
Unsafe code never grants an axiom or authorizes access in a pure proof.

For example, a wrapper reading four bytes from an external block must
establish its origin and live interval, a read loan and initialization.
Check length before indexing. Use byte operations for unaligned input.
Reject exposing the result as an unrestricted reference into that block.
Foreign origin and lifetime contracts remain assumptions until discharged
by separate evidence.

## Acceptance checks

Run `rustdoc --test --edition 2021 docs/proposals/allocation.md`.
This Rust model checks identity and extent for positive-size byte accesses.
It assumes a suitably aligned base and a valid power-of-two alignment.
The explicit end sentinel may be formed but cannot be read.

```rust
struct Block { id: u64, size: usize, initialized: usize }
impl Block {
    fn read_ok(&self, id: u64, offset: usize, width: usize, align: usize) -> bool {
        id == self.id && width > 0 && offset % align == 0 &&
        offset.checked_add(width).is_some_and(|end|
            end <= self.size && end <= self.initialized)
    }
}
let old = Block { id: 1, size: 8, initialized: 8 };
assert!(old.read_ok(1, 4, 4, 4));
assert!(!old.read_ok(1, 1, 4, 4));
assert!(!old.read_ok(1, 8, 1, 1));
assert!(!old.read_ok(1, usize::MAX, 2, 1));
let grown = Block { id: 2, size: 16, initialized: old.initialized };
assert!(!grown.read_ok(1, 0, 1, 1)); // old identity
assert!(grown.read_ok(2, 0, 8, 1));
assert!(!grown.read_ok(2, 8, 1, 1)); // uninitialized tail
```

Before enabling allocation, inject failures at creation and every growth
point. Compare owner identities and bytes before and after failed resize,
count drops for each possible initialized prefix and reject a second
release. Inspect a heap-free object for allocator dependencies.
