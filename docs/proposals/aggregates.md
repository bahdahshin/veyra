# Aggregate values and representation

BAH-84 proposes the following model for future revisions. Veyra 0.0.2
retains its [current types](../language.md) and byte-buffer ABI.

## Which values to support

| Form | Decision | Required diagnostic |
| --- | --- | --- |
| Named record | Nominal identity, explicit field types, every field supplied once | Missing, repeated, unknown or wrong-typed field |
| Tuple | Positional product with structural equality of types, including arity and order. Return several values directly | Destructuring with the wrong arity |
| Tagged enum | Nominal sum with one active variant and an exhaustive match | Payload access outside a matching arm, or missing variant |
| Option<T> and Result<T,E> | Ordinary tagged enums for absence and recoverable failure | Implicit extraction without matching or explicit propagation |
| Fixed array [T; N] | Inline storage with compile-time positive length and checked indexing | Invalid length, layout overflow or statically invalid constant index |
| Slice | Borrowed base and element count with a lifetime. Shared or exclusive access follows the underlying loan | Escaping a local array or overlapping exclusive access |
| Recursive type | Every storage cycle must cross a fixed-size indirection, such as a borrowed reference | Infinite inline representation, including mutual cycles |

Use records for named domain concepts and tuples for short intermediate
results. A tuple has no implicit conversion to a record. Parameter and
return types stay explicit. Generic aggregates need a finite concrete
layout before code generation. Use explicit owning indirection only where
an allocator is provided. Linked structures may also use indices into
caller-provided arrays. Neither approach requires tracing garbage collection.

A slice of length zero is valid even though this revision excludes
zero-length array types. For a subslice [start,end), require
start ≤ end ≤ length before deriving an address. A dynamic violation
traps for indexing or returns None for the checked access API.
Copying a shared slice copies only its descriptor. An exclusive slice
moves unless explicitly reborrowed for a shorter lifetime.

## Layout contract

Default layout is private to the compiler. Source code cannot observe
offsets or assume a stable tag encoding for it. Offer an opt-in
`repr(C)` for records and tagged sums with a target-specific layout
descriptor. Reject unrepresentable or private-layout fields at that
boundary. Keep tuples, closures and borrowed slices out of the initial
foreign ABI. No packed records, overlapping fields or user-selected
alignments in the first revision.

1. Lay out record fields in declaration order. Round each offset up
   to the field's ABI alignment. Round total size to the maximum alignment.
   Reject an empty foreign record. Array stride is the padded element size.
2. For an exposed sum, use a u32 tag with declaration-order discriminants
   starting at zero and a separate payload union aligned for the largest
   required alignment. Size the union to the maximum payload size rounded
   to that alignment. A fieldless sum uses the tag alone. Reject an invalid
   tag before constructing a typed value. For an exposed Option, None is
   tag zero and Some is one. For Result, Ok is zero and Err is one.
3. Check every addition, multiplication and rounding step against the
   target's maximum object size. Reject an overflow at layout time. Export
   target identity, size, alignment, discriminants and field offsets for
   comparison by the foreign caller. The caller must agree on calling
   convention separately.
4. Padding and inactive payload bytes are never read as data. Compare
   logical fields, never raw storage. Use explicit serialization for
   wire formats including byte order and lengths.

## Construction, use and destruction

Evaluate initializers in source order, recording each successful field.
A whole value becomes available only after complete initialization.
On recoverable early exit, clean up completed initializers in reverse
completion order. A trap is terminal and provides no cleanup guarantee.
Destruction of a complete aggregate visits live fields in reverse
declaration order, array elements in reverse index order and only the
active variant. Moving a field clears its live bit. Reject whole-value
reads until the field is restored. Forbid partial moves from a type with
custom destruction. Aggregates move by default. Explicit Copy requires
every component to be copyable and no destructor.

For example, building a record with an owned buffer and a parsed header
can fail while parsing the header. Only the initialized buffer must be
released. Returning a Result carrying the record transfers its ownership
to the caller. A subsequent read through the moved local is invalid.

## Layout acceptance examples

Run `rustdoc --test --edition 2021 docs/proposals/aggregates.md`.
The model uses explicit target limits to exercise offsets and overflow.
For a target with u32 alignment four, a byte, a u32 and a byte occupy
12 bytes. A tag plus an eight-aligned eight-byte payload occupies 16.

```rust
fn layout(fields: &[(u64, u64)], max: u64) -> Option<(Vec<u64>, u64, u64)> {
    let align = |n: u64, a: u64| n.checked_add(a - 1).map(|x| x & !(a - 1));
    let (mut end, mut largest) = (0, 1);
    let mut offsets = Vec::new();
    if fields.is_empty() { return None }
    for &(size, a) in fields {
        if !a.is_power_of_two() || size == 0 || size % a != 0 { return None }
        let start = align(end, a)?;
        offsets.push(start);
        end = start.checked_add(size)?;
        largest = largest.max(a);
    }
    let size = align(end, largest)?;
    (size <= max).then_some((offsets, size, largest))
}
assert_eq!(layout(&[(1,1),(4,4),(1,1)], 12), Some((vec![0,4,8],12,4)));
assert_eq!(layout(&[(4,4),(8,8)], 16), Some((vec![0,8],16,8)));
assert_eq!(layout(&[(4,4),(1,1)], 7), None); // tail padding
assert_eq!(layout(&[(u64::MAX,1),(4,4)], u64::MAX), None);
assert_eq!(layout(&[(1,1),(1,1)], 2), Some((vec![0,1],2,1)));
```

Before enabling the ABI, compare these fixtures with measured offsets,
sizes and alignments in both emission modes. Test the cleanup rule by
failing each initializer in turn and checking an exact release log.
