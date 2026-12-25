# Functional abstraction and explicit types

[BAH-94](https://linear.app/bahdahshin/issue/BAH-94) proposes a future
mode for hosted and freestanding programs. The [0.0.2 grammar](../grammar.md)
remains unchanged. The examples here use proposed syntax. Requiring
explicit local types changes existing programs and needs a separate
language version under [the evolution policy](../conformance.md).
Migrate existing inferred locals by spelling out their checked types.

## One reusable computation

```text
enum Option<T> { None, Some(T) }

fn map<T, U>(f: fn(T) -> U, input: Option<T>) -> Option<U> {
    match input {
        None => None,
        Some(value) => Some(f(value))
    }
}

fn bump(x: u8) -> u8 { x + 1u8 }

fn read_next(bytes: [u8; 2], index: u32) -> Option<u8> {
    let item: Option<u8> = if index < 2u32 {
        Some(get(bytes, index))
    } else { None };
    map(bump, item)
}

proof wraps(x: u8) {
    match read_next([x, 0u8], 0u32) {
        Some(byte) => byte - 1u8 == x,
        None => false
    }
}
```

The index guard prevents an out-of-bounds access. For 255 the payload
becomes zero and subtracting one wraps back to 255. Index 2 returns
`None` without invoking `bump`. Check the proposition over all 256 inputs
once both the verifier and replay interpreter support these constructs.
The proposition covers the first byte only.

## Which types may be inferred

Require types on parameters, results, local declarations, constants and
anonymous function signatures. Permit syntax-directed inference of
subexpressions, pattern fields and generic call arguments.

1. Give each generic parameter a fresh variable at a call. Match actual
   arguments and the expected result against the declared signature by
   structural unification, with nominal identity for declared data types.
   Check arity, apply the occurs check and require repeated uses of the
   same variable to agree exactly.
2. Infer pattern variables from the scrutinee's declared fields. Resolve
   a bare variant only when its type is unique in context. An expected
   `Option<u8>` makes `None` unambiguous. Require explicit qualification
   or type arguments if constraints leave more than one solution.
3. Never promote integers or infer a compiler-dependent representation.
   In `map(bump, item)` both parameters resolve to `u8`. Replacing
   `item` by `Some(1)` conflicts with the unsuffixed literal's `u32`
   type. Diagnose the conflicting argument and suggest `1u8` where valid.
   Reject an unannotated `let item = None` at its declaration.

## Generic compilation

Use rank-one parametric polymorphism with explicit parameters on named
definitions. Check each body once under abstract types. A generic
parameter may move but cannot be duplicated or compared without an
applicable constraint. Start with built-in capabilities for copying and
calling. Defer user-defined constraint search, specialization by overlap,
higher-kinded types, higher-rank arguments and polymorphic local bindings.

Generate a concrete body per reachable tuple of type arguments. Reuse
an instance by declaration identity and normalized type tuple. Compile
generic functions passed as values only after resolving all arguments.
Report instantiated types and code sizes. Specialization permits direct
calls and avoids boxing but can enlarge binaries. Use an explicit
compilation budget and fail with the expansion chain on exhaustion.
Forbid recursion at different instantiations. No implicit dictionary,
garbage collector or deferred computation is required.

## Data and exhaustive matching

Use nominal records for products and closed tagged enums for sums,
including `Option<T>` and `Result<T, E>`. Evaluate fields left to right.
Construct exactly the active payload. Require finite inline size, rejecting
direct and mutual by-value layout cycles. Default to move semantics.
Permit explicit Copy only when all fields support it and no destructor
is required. Internal layout is opaque. Require an explicit reviewed
representation before crossing an ABI boundary.

Evaluate a scrutinee once. Test arms in source order without moving
payloads during selection. Move or borrow only the chosen payload,
drop unbound owned fields once, and evaluate only the chosen expression.
Require a common result type. Accept wildcard, binding, record, Boolean
and nested variant patterns. For integers permit literal tests but require
a catch-all initially. Defer guards and overlapping alternatives within
one pattern.

Check coverage by constructor specialization. Split a column by each
possible Boolean, variant or single product constructor, replacing the
column by its fields. Expand catch-alls across all cases. For integers
also check the residual case outside the listed literals. A branch with
no rows witnesses missing input. A row with no columns remaining covers
the current branch. Reject an arm covering no new values. Report one
uncovered pattern on failure. For `Option<bool>`, the pair `None` and
`Some(true)` leaves `Some(false)`. A wildcard before `Some(true)`
makes the latter unreachable.

## Callables, effects and termination

Keep strict, left-to-right calls. A typed anonymous function such as
`fn(x: u8) -> u8 { x + 1u8 }` with no environment can inhabit the existing
function pointer type. Capturing functions require an explicit capture
list, an inline environment and a distinct callable type. Use a generic
`F: Call(T) -> U` in place of the thin pointer parameter for reusable
pure closures. Reject a capturing argument to the example's thin `map`.
Track consuming and exclusive calls separately. Mutable captures and
foreign effects cannot enter pure calls or proof evaluation, even through
higher-order parameters. Require statically checked pure callables.

Allow only direct tail recursion with an unsigned countdown parameter n,
a dominating positive guard and a same-width `n - 1` argument. Other
arguments are evaluated before rebinding. Reject mutual recursion, self
as a value, indirect cycles and unguarded subtraction. Lower accepted
tail calls to jumps. The measure decreases in the naturals. Pure calls
can still trap. A totality claim requires a value for every input,
including all higher-order applications reached by the computation.

Keep [finite verification](../finite-logic.md) domains unchanged.
Check only concrete instantiations. Count constructor, match and closure
creation each as a visit plus evaluated subexpressions. Charge each
tested pattern node and each invoked body. Preserve budgets across tail
calls. Reject unsupported evidence until both evaluation paths and a
versioned evidence format agree on costs. No optimization may change
which traps or effects are observed.

## Executable design check

Run `rustdoc --test --edition 2021 docs/proposals/functional.md`.
The Rust model checks the proposed example and its skipped call.
The second check demonstrates the expected missing-pattern rejection.

```rust
fn map<T, U>(f: fn(T) -> U, input: Option<T>) -> Option<U> {
    match input { None => None, Some(v) => Some(f(v)) }
}
fn read_next(bytes: [u8; 2], i: usize) -> Option<u8> {
    map(|x: u8| x.wrapping_add(1), bytes.get(i).copied())
}
for x in 0..=u8::MAX {
    assert_eq!(read_next([x, 0], 0).unwrap().wrapping_sub(1), x);
    assert_eq!(read_next([x, 0], 2), None);
}
assert_eq!(map::<u8, u8>(|_| panic!("unexpected call"), None), None);
```

```compile_fail,E0004
fn missing(x: Option<bool>) -> bool {
    match x { None => false, Some(true) => true }
}
```
