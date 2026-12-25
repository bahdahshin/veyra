# Closure environments, ownership and cost

[BAH-95](https://linear.app/bahdahshin/issue/BAH-95) proposes an extension
for hosted and freestanding Veyra. The [current representation](../language.md)
supports only environment-free function pointers. The following syntax
is illustrative and requires a new language mode. Existing function
pointer layout and calling conventions remain unchanged.

## An allocation-free reader

```text
fn inspect<F: Call(u32) -> u8>(read: &F) -> u8 {
    read(0u32) + read(1u32)
}

fn sample(bytes: &[u8; 4], bias: u8) -> u8 {
    let read: impl Call(u32) -> u8 =
        fn [share bytes, copy bias](i: u32) -> u8 {
            get(bytes, i) + bias
        };
    inspect(&read)
}
```

Here `share bytes` reborrows the four-byte region. Only a pointer and the
bias enter the environment. Both reads keep bounds checks. Given bytes
[250, 1, 2, 3] and bias 5, the first call yields 255 and the second 6.
The sum wraps to 5. No reference escapes the call to `sample`.

## Capture rules

Every captured local must appear once with a mode in the capture list.
Any referenced local outside that list is an error. Module functions
and constants need no environment. Reject redundant entries and
overlapping captures when either takes ownership or exclusive access.
Evaluate capture entries in source order at construction. Start with
whole named bindings and direct reborrows. Defer arbitrary capture
expressions and disjoint field inference.

| Mode | Stored field | Caller obligation |
| --- | --- | --- |
| `copy x` | Independent value of type T | T supports Copy. Source remains usable. |
| `move x` | Owned T | Source becomes uninitialized. Transfer its drop obligation. |
| `share x` | Shared reference to T | Keep referent live and prohibit mutation, moves and destruction during the loan. |
| `exclusive x` | Exclusive reference to T | Require unique access and suspend competing uses for the loan. |

For reference bindings, borrowing captures reborrow the referent.
Never extend a parent loan. An exclusive reborrow also suspends its
parent's conflicting accesses. Moving a reference transfers its existing
lifetime constraints. Reject capture of uninitialized or partially
initialized values. Capturing a whole aggregate requires all active
fields initialized. Construction failure cleans up constructed fields
in reverse order on recoverable exits. No trap unwinding is promised.

The environment may escape only when all its loans outlive every use,
including cleanup, in the destination. Propagate these constraints
through returns, generic calls, nested closures and aggregate storage.
An explicit move of an environment cannot prolong a borrow. Reject a
returned closure borrowing a local buffer. Accept the corresponding
owned-buffer capture when the result has no shorter-lived fields.

## Invocation and cleanup

Each expression has a unique concrete environment type. An annotation
such as `impl Call(u32) -> u8` fixes the signature and capability while
hiding that type. One binding or opaque return has one concrete type.
Two different capturing expressions cannot occupy the same typed slot
merely because they accept the same arguments. Use an explicit sum and
match for a finite set of alternatives.

| Capability | Receiver | Operations allowed |
| --- | --- | --- |
| `Call` | Shared borrow | Repeated reads, no mutation or consumption |
| `CallMut` | Exclusive borrow | May mutate captured state, sole active call |
| `CallOnce` | Owned environment | May move fields out, consumes receiver |

Require the weakest receiver permission sufficient for the body. Owning
a buffer and reading it repeatedly permits `Call`. Taking the buffer
out requires `CallOnce`. Exclusive captures require at least `CallMut`.
A reusable closure must restore initialization on every returning path.
A consuming call drops remaining owned fields once, in reverse capture
order, including on a recoverable error. Moving a field out transfers
that obligation to its new owner. Dropping a never-invoked closure
also drops all owned captures. Borrowed fields never drop the referent.

Track effects independently of receiver permissions. Require pure
callables for pure higher-order parameters. Exclude exclusive captures,
mutation, volatile reads, external calls and effectful cleanup from
proofs. Allow immutable captures over valid inputs when their computation
is modeled by both proof evaluators. Evaluate the receiver before the
arguments, then evaluate arguments strictly left to right. Preserve fuel,
trap order and sites. Never quantify over addresses or assume a callback
satisfies a contract from its type alone.

## Representation and cost accounting

Compile a concrete closure as an inline record plus a statically selected
function accepting the environment receiver and explicit arguments. The
symbol is part of the instantiation and occupies no record field. There
is no allocation for closure construction, invocation, movement or drop.
Explicit allocation in a captured value's construction, body or destructor
must be accounted for separately. Generic specialization can increase
code size. Reject implicit boxing or conversion of a capturing closure
to a thin `fn` pointer. No closure representation crosses a foreign ABI.

Lay fields out in capture order. Starting at zero, round each offset up
to the field alignment and advance by the field size. Round final size
up to the maximum alignment. Use checked layout arithmetic and reject
target overflow. The empty record has size zero and alignment one.
This defines a logical storage budget before optimization. An escaping
closure needs caller-owned result storage. Report stack and spill costs
from generated code separately.

| Environment on a target with 8-byte pointers and pointer alignment 8 | Offsets | Size |
| --- | --- | --- |
| No captures | None | 0 bytes |
| Shared fixed buffer and byte bias | 0, 8 | 16 bytes |
| Owned four-byte buffer and byte bias | 0, 4 | 5 bytes |
| Exclusive fixed buffer | 0 | 8 bytes |

A shared receiver passes one pointer regardless of payload size. A move
transfers one record and may materialize a full record copy. Treat
closure values as move-only by default. Permit explicit copying only
when all fields permit it and no destructor or exclusive loan is present.
A copied shared reference keeps its loan live through the last use of
either copy. Report capture modes, field offsets, logical bytes per copy
and move, and dispatch form per instantiation. Inspect generated helpers
and stack usage before promising a particular machine cost.

## Acceptance checks

For implementation review, run the example in hosted and freestanding
modes. Compare wrapping results, inspect both objects for allocator
dependencies, and measure frame sizes and copies with optimization on
and off. Include a large owned buffer and its borrowed counterpart.
Reject a second consuming call, concurrent exclusive access, an omitted
capture, an escaping local loan and implicit boxing. Exercise cleanup
on early return with a drop counter.

The following Rust models test the chosen layout and lifetime rules
independently of future compiler support. Run
`rustdoc --test --edition 2021 docs/proposals/closures.md`.

```rust
use std::mem::{align_of, offset_of, size_of};
#[repr(C)]
struct Reader<'a> { bytes: &'a [u8; 4], bias: u8 }
#[repr(C)]
struct Owned { bytes: [u8; 4], bias: u8 }
assert_eq!(size_of::<Owned>(), 5);
if size_of::<usize>() == 8 && align_of::<&[u8; 4]>() == 8 {
    assert_eq!(offset_of!(Reader<'_>, bias), 8);
    assert_eq!(size_of::<Reader<'_>>(), 16);
}
let env = Reader { bytes: &[250, 1, 2, 3], bias: 5 };
let read = |i: usize| env.bytes[i].wrapping_add(env.bias);
assert_eq!(read(0).wrapping_add(read(1)), 5);
```

```compile_fail,E0373
fn escapes() -> impl Fn() -> u8 {
    let bytes = [1u8; 4];
    || bytes[0]
}
```

```compile_fail,E0382
let data = String::from("owned");
let consume = move || data;
let _moved = consume();
let _again = consume();
```
