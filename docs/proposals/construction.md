# Building larger programs in Veyra

[BAH-87](https://linear.app/bahdahshin/issue/BAH-87) proposes a future language
mode for hosted and freestanding programs. The [0.0.2 language](../language.md)
remains single-file and nonrecursive. All Veyra fragments below illustrate
the proposal. Before shipping, follow [change review](../conformance.md),
including a breaking-change review for explicit local types and new keywords.

## Control flow that computes a value

Keep two-armed `if` expressions. Check both branches against the same result
type and run only the selected branch. Use an exhaustive `match` to select
by tag. Keep short-circuit Boolean operators. Use a bounded left fold for
iteration so the state crossing a back edge is explicit.

```text
const COUNT: u32 = 3u32 + 1u32

fn checksum(data: [u8; 4]) -> u8 {
    fold i: u32 in 0u32..COUNT with acc: u8 = 0u8 {
        acc + get(data, i)
    }
}
```

Evaluate the lower endpoint, exclusive upper endpoint and seed once in
that order, including the seed on an empty range. Each iteration consumes
the old accumulator and supplies a new value of the same type. Indices
are immutable. For `lo >= hi` return the seed. Otherwise increment only
while `i < hi`, so even an upper endpoint of `u32::MAX` permits no index
wrap. This example visits 0, 1, 2, 3 and sums bytes modulo 256. No list
or iteration count proportional to the input is stored. Defer arbitrary
`while`, unbounded loops and early exits until their progress and resource
cleanup can be checked.

The variant is the natural distance `max(hi - i, 0)` in mathematical
integers. To justify an invariant I, check I on the seed, show that each
executed step is defined and preserves I at the next index, and derive the
result from I at exit. For the example, I states that acc equals the sum
of the first i bytes modulo 256 and that i is at most 4. This discharges
the index bound by the loop guard. These are design obligations. No
unchecked invariant becomes a checker assumption. For finite proofs
evaluate every reached step of every assignment, including guards, charge
one visit per test plus evaluated subexpressions and stop on exhaustion.

## Direct recursion and constants

Permit a self-call only in tail position with a designated unsigned
parameter n and the literal argument `n - 1` at its width. Require the
positive branch of `if n > 0` to dominate the call, with zero at the same
width. Disallow self as a value, mutual recursion, changing type arguments,
and indirect cycles. Reject non-tail calls even when a smaller argument
is apparent. This makes constant call depth implementable by a jump.

```text
fn count(n: u8, acc: u32) -> u32 decreases n {
    if n > 0u8 { count(n - 1u8, acc + 1u32) } else { acc }
}
proof bounded(n: u8) { count(n, 0u32) <= 255u32 }
```

Evaluate replacement arguments left to right using the old frame before
rebinding any parameter. Reject loans into storage that would be dropped
by frame reuse. The measure decreases in the naturals and cannot underflow.
The largest byte needs 255 jumps. Preserve per-case fuel across jumps.
Termination alone does not prove absence of traps.

Evaluate explicitly typed constants in source order using the same pure
operations, width, trap sites and budgets as a closed proof case. Allow
earlier constants and functions. Require a value even if unused. Reject
cycles, foreign calls, unsupported target-dependent operations, traps and
exhaustion. Embed the typed value with no runtime initializer. Include
its source dependencies in proof and recompilation inputs.

## Errors and recovery

Model recoverable errors with the tagged sum `Result<T, E>`. A postfix
`?` evaluates its operand once. On `Ok` it yields the payload. On `Err`
it returns that error from the function after dropping live owned locals
in reverse construction order. Require the same error type in the
enclosing result. Keep propagation outside fold bodies initially to
preserve the single back edge. Exhaustive matching permits explicit
recovery, for example mapping a missing byte to a caller-supplied default.
Proofs must inspect result tags. A handled error can satisfy a claim.
A division trap, bounds trap or exhausted checker cannot be caught as
a result. Defer unwinding and exceptions across native frames.

## Source graph and linking

1. A build lists a root and package-relative source paths. Require one
   unique module per path, for example `math/bytes.vy` declares
   `module math.bytes`. Reject path aliases, escapes and duplicates.
2. Resolve `import math.bytes.checksum` only against that source set.
   Names are private unless declared `pub`. No wildcards, implicit
   re-exports or shadowing. Reject import cycles with the module path
   chain. Check dependencies before dependents, with lexical module order
   for ties. Keep declaration order within each file.
3. Start with whole-program compilation. Require one root entry for a
   hosted executable. Permit entry-free libraries. Verify every reachable
   module's declarations before emission, including unused proofs.
   Multi-file evidence must bind every path and source byte in dependency
   order with unambiguous length prefixes and a new format version.
4. Permit later separate native compilation only with checked interface
   records containing package/module identity, public signatures, effects,
   representation, target, compiler version and dependency identities.
   Bind each object to exact source and transitive build inputs. Recheck
   proof bodies from source, including private helpers. A changed private
   helper invalidates dependent evidence even with an unchanged interface.
   Reject duplicate definitions, missing exports or stale/incompatible
   records before linking. Use module-qualified symbol identities with
   explicit names for external exports.

## Foreign boundary

Restrict initial imports to explicit unsafe declarations of fixed-arity
C ABI functions over fixed-width unsigned scalars. An example import
`unsafe extern "C" fn read_port(port: u32) -> u8` requires an explicit
contract naming the symbol, target ABI, valid ports, device side effects,
required privileges, failure behavior and return or divergence guarantee.
Require no unwinding across this boundary. A call must be inside an
unsafe block of an effectful routine, with evidence that the preconditions
hold. List foreign contracts as trusted assumptions in the build report.
Exclude such calls transitively from pure code, constants and proofs,
even behind a false guard. Do not import postconditions as axioms.
Defer variadics, callbacks, borrowed storage and implicit ABI conversions.

## Implementation checks

Reject a fold returning a different state type, a countdown outside its
positive guard, an unused trapping constant and a foreign call in a proof.
Test private import rejection and stale evidence by editing a private
callee without changing its signature. Compare hosted and freestanding
checksum results against this executable Rust oracle. It tests the proposed
semantics only. Run `rustdoc --test --edition 2021 docs/proposals/construction.md`.

```rust
fn checksum(bytes: &[u8; 4], lo: u32, hi: u32, seed: u8) -> u8 {
    (lo..hi).fold(seed, |acc, i| acc.wrapping_add(bytes[i as usize]))
}
assert_eq!(checksum(&[255, 1, 2, 3], 0, 4, 0), 5);
assert_eq!(checksum(&[0; 4], 9, 4, 7), 7);
assert_eq!((u32::MAX - 1..u32::MAX).count(), 1);
for initial in 0..=u8::MAX {
    let (mut n, mut acc) = (initial, 0u32);
    while n > 0 {
        (n, acc) = (n.checked_sub(1).unwrap(), acc + 1);
    }
    assert_eq!(acc, u32::from(initial));
}
```
