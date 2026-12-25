# Ownership, borrowing and verification

[BAH-85](https://linear.app/bahdahshin/issue/BAH-85) proposes a static
ownership discipline for a future Veyra revision. The
[current execution model](../execution.md) retains immutable values.
The following rules apply to Veyra programs. Compiler implementation
proofs about Rust values do not discharge them.

## Values and places

A place is a local followed by zero or more field or index projections.
The checker tracks which leaf places hold initialized values, who owns
them and which loans are live at each control-flow point. A new binding
is immutable by default. Require a mutable binding for replacement or
exclusive borrowing. Keep ordinary functions pure by default. An explicit
effect on a function signature must cover writes observable by its caller.

Use affine ownership. Assignment, argument passing, returning and capture
by value transfer a live non-Copy value and clear its source. Unused live
values are dropped on normal exit. Permit implicit copies of scalars,
function pointers, shared references and existing byte buffers. New
aggregates opt into Copy only if all fields are Copy and there is no
destructor. Owning allocation handles and exclusive references never copy.

| Operation | Preconditions and transition |
| --- | --- |
| Read or copy | Initialized place, no overlapping exclusive loan through a different path |
| Move or drop | Initialized, no overlapping loan. Clear the live bits. Require ownership |
| Initialize | Uninitialized destination, no overlap with a loan. Set bits only after the initializer succeeds |
| Replace | Mutable, initialized, exclusive access. Evaluate replacement first, drop old value once and install new value |
| Shared borrow | Initialized, no overlapping exclusive access. Freeze mutation until all shared loans end |
| Exclusive borrow | Initialized mutable place, no overlapping loans. Suspend access through the owner during the loan |

An exclusive reference permits reads and replacement. Moving a value out
through it requires atomic replacement at the language level so the
owner always receives initialized storage back. This rule provides no
cross-thread synchronization. Drop runs through the owner, never a loan.

## Lifetimes and overlap

Use explicit lifetime relationships at function boundaries and infer
loan endpoints from last use within a body. A loan cannot outlive its
storage. A returned reference must derive from an input with the declared
lifetime or static storage. A shorter reborrow suspends incompatible
access through its parent until the child ends. Capturing a loan extends
its required lifetime through the last use of the environment.

Distinct record fields and provably different constant indices are
disjoint. Treat unknown indices as overlapping. For dynamic partitions,
offer a checked split of one exclusive slice at k into [0,k) and [k,n)
after validating k ≤ n. The original slice remains suspended. Reject
taking two mutable views by guessing that runtime indices differ.

## Partial values and joins

Track a separate live bit for each field of an ordinary record. Moving a
field leaves disjoint fields usable. Reject a whole read or borrow until
every field is live again. Forbid partial moves of custom-drop values
and moves through dynamic indices. Use checked replacement instead.

At branch joins, intersect definitely initialized sets and union possible
loans. Track possibly live values separately for cleanup. A value moved
on one path is unreadable after the join. Use a runtime drop flag when
cleanup depends on the path. Reinitialization drops any still-live old
value first. Compute the same invariants at loop headers until stable.
Reject a back edge that fails a required initialization or loan condition.

On normal and recoverable exits, release live fields exactly once in
reverse declaration order for a complete aggregate. Failed construction
unwinds completed initializers in reverse completion order. A terminal
trap does not promise cleanup. Forbid implicit throwing destructors.

## Proof obligations

Represent the heap assertion for a place by its allocation identity,
live range, initialized fields, value and permission. A shared loan
preserves a read-only snapshot. A writer consumes exclusive access and
must restore validity at loan end. For a split, prove the ranges are
disjoint and cover the original range. A transition preserves unrelated
places. On deallocation consume ownership and show that no loan remains.
The verifier must check these obligations on every reachable path.
Keep effectful expressions out of finite proofs until a stateful proof
rule and replay implementation exist. User assertions cannot bypass
borrow checking.

## Acceptance cases

* Accept reading a borrowed byte, ending the loan and then replacing
  the byte. Reject replacement while a later read through the loan exists.
* Reject returning a reference into a local buffer and moving an owner
  while a closure still uses its loan.
* Reject double destruction and reading an aggregate after one branch
  moved a field. Accept restoring that field before the read.

Run `rustdoc --test --edition 2021 docs/proposals/ownership.md`.
This small Rust model checks one two-field transfer and branch cleanup.
Each bit represents a separate owned field.

```rust
#[derive(Clone, Copy)]
struct Record { live: u8, borrowed: u8 }
impl Record {
    fn take(&mut self, mask: u8) -> bool {
        if self.live & mask != mask || self.borrowed & mask != 0 { return false }
        self.live &= !mask;
        true
    }
}
let mut r = Record { live: 0b11, borrowed: 0b01 };
assert!(!r.take(1));              // protected by a loan
assert!(r.take(2));               // disjoint field
assert!(!r.take(2));              // second move
r.borrowed = 0;
assert!(!r.take(3));              // partial record
r.live |= 2;                      // successful reinitialization
let mut moved = r;
assert!(moved.take(1));
assert_eq!(moved.live & r.live, 2); // only the second field is definite
for mut path in [moved, r] {
    let to_drop = path.live;
    assert!(path.take(to_drop));
    assert!(!path.take(to_drop));
}
```
