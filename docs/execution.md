# Veyra 0.0.2 execution, memory and effects

The rules below start with a program that has passed [parsing and
typechecking](grammar.md). They describe the meaning of a source computation
with sufficient resources, the limits applied during verification and `eval`,
and the observations expected from native code. The [checks and limitations](#checks-and-limitations)
describe the evidence for their agreement.

## Outcomes and observations

For a pure expression, observe its returned value or the first trap and
its source site. For a hosted program also observe the bytes sent to stdout
and exit status. For a freestanding call observe the value returned to the
caller or transfer to the trap handler. Timing, stack addresses, compiler
diagnostics and the number of physical copies are outside the source result.

| Event | Meaning | Example |
| --- | --- | --- |
| Normal return | Evaluation finishes with a value. | `255u8 + 1u8` returns `0u8`. |
| Trap | A defined, terminal failure at a particular operation. No source handler or continuation runs. | `1 % 0` or `get([3u8], 1)`. |
| Divergence | Evaluation continues forever without returning or trapping. | No construct for unbounded iteration or recursion exists in closed Veyra. An external callback could spin. |
| Rejection or tool error | A phase fails to accept, build or run the requested program. | A type error, a false proof, a missing hosted entry or a linker failure. |
| Resource exhaustion | A configured limit or host resource prevents completion. | The evaluator runs out of steps, or the host runs out of stack. |
| Panic | A Rust failure in the tooling, emitted program or embedding environment. Veyra has no panic expression. | A failing Rust `println!` can panic. The CLI compiles native artifacts with `panic=abort`. |
| Undefined behavior | A violation of a native safety precondition removes guarantees about the execution. There is no corresponding Veyra result. | Passing an invalid Rust `bool` representation through the ABI, or an out-of-bounds unchecked Rust read. |

Only the first three rows describe pure source execution. A dynamic trap
during a proof causes verification to fail. A panic, process abort, timeout
or limit diagnostic cannot count as a source trap, a proof of divergence or
a verified result. Exit status alone does not identify the cause.

## Values and memory

An execution uses a fixed table `D` of ordinary function definitions and a
finite environment `ρ` of local names bound to values. The table includes
their bodies and ordered parameter lists. Lookup prefers locals and uses
only statically visible definitions. Proofs and the output-only entry have
no callable values.

| Source type | Abstract value | Reference evaluator | Generated Rust |
| --- | --- | --- | --- |
| `bool` | False or true | Scalar 0 or 1 | `bool` |
| `u8`, `u32` | Unsigned integer of width 8 or 32 | Width-bounded `u64` | `u8`, `u32` |
| `[u8;N]` | Ordered tuple of `N` initialized bytes, `1 ≤ N ≤ 256` | `Vec<u8>` | `Copy`, `repr(C)` struct with one `[u8; N]` field |
| `fn(A₁,…,Aₖ)->R` | Identity of a pure definition of that signature | Definition index | `extern "C" fn` pointer with corresponding signature |

`unit` marks the output entry's result. A print literal supplies decoded
UTF-8 bytes to that entry. Neither is a general stored value.

There is **no mutable source store**. Reading a binding, passing an argument
and returning a result have value semantics. A binding lasts for its lexical
body. Returning a buffer preserves its contents after local bindings disappear.
Copies and internal sharing of identical immutable data are indistinguishable
to source code. No address, object identity, uninitialized value, pointer
arithmetic, borrow, allocation, deallocation or destructor is observable.
There are no concurrent agents, atomics, volatile accesses or data races in
the source language. There is no user-visible ownership or allocator protocol.

The implementation may allocate and copy. The Rust compiler and reference
evaluator use heap-backed collections. Generated pure bodies use locals and
by-value data with no explicit heap allocation. On the tested x86-64 Linux
host a byte buffer has size `N` and alignment 1. Rust and the target ABI
determine register use, stack layout, function pointer representation and
copy helpers. There is no promise of a fixed stack bound, allocation-free
hosted I/O, stable cross-target ABI or constant-time execution.

## Operational rules

Write `Eρ(e)` for evaluation of a typed expression with `D` fixed. A finite
evaluation yields `Return(v)` or `Trap(kind, site)`. Use the following
sequencing rules, where `k` is the rest of the computation.

```text
bind(Return(v), k)     = k(v)
bind(Trap(kind, s), k) = Trap(kind, s)
bind(diverge, k)       = diverge

Eρ(Let(x, a, b)) = bind(Eρ(a), v ↦ Eρ[x ↦ v](b))
Eρ(get(b, i))    = bind(Eρ(b), bytes ↦
                      bind(Eρ(i), j ↦
                          if j < length(bytes) then Return(bytes[j])
                          else Trap(Bounds, site(get))))
```

In each rule below, “evaluate” sequences with `bind`. Evaluate each required
subexpression exactly once, in the order given. Lists use the same rule
from first to last. No later expression or enclosing operation runs after
a trap. A diverging subcomputation prevents all subsequent steps.
Finite results are those obtained by a finite application of these rules.

| Form | Evaluation |
| --- | --- |
| Integer or boolean literal | Return the parsed value at its declared or inferred type. Out-of-range text is rejected by the parser. |
| Name `x` | Return `ρ(x)` if bound, otherwise the visible function in `D`. |
| `[e₁,…,eₙ]` | Evaluate all elements in order and return their byte tuple. |
| `Let(x, a, b)` | Evaluate `a` in `ρ` to `v`. Evaluate `b` in `ρ[x ↦ v]` and return its result. The initializer runs even if `x` is unused. |
| `if c { a } else { b }` | Evaluate `c` and then just the selected block, `a` for true or `b` for false, in the same environment. |
| `!e` | Evaluate `e` and return its boolean complement. |
| `a && b` | Evaluate `a`. Return false if false, otherwise evaluate `b`. |
| `a \|\| b` | Evaluate `a`. Return true if true, otherwise evaluate `b`. |
| Other binary operators | Evaluate the left operand and then the right operand. Apply the scalar rules below. |
| `get(b, i)` | Evaluate the buffer, then the `u32` index. If `i < N` return the byte at zero-based position `i`. Otherwise trap with `Bounds` at the `get` token. |
| Ordinary `f(a₁,…,aₖ)` | Evaluate `f` to a definition, then each argument in the caller's `ρ`. Evaluate that definition's body with a fresh environment binding its parameters to those values. Return the body's result. |

Grouping disappears and block bindings become nested `Let` expressions
as described in the [grammar](grammar.md#syntactic-grammar). The `get`
rule takes priority over calls, including `(get)(b, i)`. There is no
separate evaluation of a `get` function value. Ordinary calls are strict
even for unused parameters. Functions can be selected, passed and returned,
but capture no local environment. There is no deferred computation or
memoization. The only `Print` form is handled by the [entry rules](#entry-points-and-effects).

For unsigned operands `a` and `b` of the same width `w`, reduce each `+`,
`-` and `*` result modulo `2^w`. For `/` and `%` with `b = 0`, trap with
`DivZero` at the operator token. Otherwise the quotient is `q = floor(a/b)`
and the remainder is `a − bq`. Ordering uses unsigned magnitude. Equality
and inequality compare scalar values of the same type. Comparisons yield
booleans. Function and buffer equality are ill-typed.
See the [evaluator arithmetic proof](o3.md) for the checked arithmetic
model and its assumptions.

Sites use the lexer token's one-based line and column. An error in a
called body retains the failing operation's site. For example, evaluating
`get([1u8 / 0u8], 2)` traps at `/` before the index or bounds check.
Replacing the element with `1u8` moves the trap to `get`.

## Termination and resource limits

Normal return and trapping both end source evaluation. An expression
diverges if evaluation follows an infinite path of required subcomputations.
Each step selects a child expression or called body after all its required
predecessors have returned. A skipped branch cannot cause divergence.
Ill-typed trees are outside this model. The intended termination argument
for closed, well-typed source with unlimited resources is as follows.

1. Scalar and buffer values are already finite. A function value is
   terminating at its type if, on every tuple of terminating arguments, its
   body traps in finite time or returns a terminating result in finite time.
   This definition recurses on the smaller argument and result types.
2. Within a body, structural induction on expressions with terminating
   bindings gives that property or a finite trap. The call case uses the
   property of the **evaluated callee**, including a function parameter.
3. Consider ordinary definitions in declaration order. Each may use the
   property for earlier globals. There are no recursive definitions. Apply
   the argument to a numeric entry or a proof body.

This is a proof sketch. A higher-order call can invoke a later definition
passed as an argument, so definition indices alone need not decrease during
execution. No termination theorem for the Rust implementation, external
callbacks, trap handlers or I/O follows from this argument.

### Bounded evaluation and proofs

[`Evaluator::eval`](../src/lib.rs) implements a bounded execution for pure
`eval` and proof checking. Start the root body at depth 0 with zero steps.
On each expression visit, including the root, increment steps. Fail if
steps exceed 1,000,000, then fail if depth exceeds 768. Otherwise apply the
rule. The Rust `verify` API can supply a different step limit for tests.
Every recursive evaluation uses parent depth plus one. Siblings
share the accumulated steps but start at the same depth. Entering a called
body consumes a visit like any other expression. List traversal, grouping,
skipped operands and the special `get` callee add no visits. Parsing and
typing have [separate limits](grammar.md#parser-side-conditions).

`Program::load` parses and typechecks the whole file before the verifier visits
proofs in declaration order. Visit tuples in parameter order, first binder
outermost, `false` before `true` and bytes from 0 through 255. The empty
product has one tuple. The typechecker rejects unsupported binders and
products above 65,536. The only binder types are `bool` and `u8`.
Reset the evaluator's step count for **each tuple**.

- Only a return of true for every tuple verifies that declaration.
- False supplies a counterexample. A trap reports the bindings and failing
  site. A limit leaves the claim unresolved. Each failure stops checking
  and prevents execution or emission for that request.
- Proofs are erased before native execution. Their success establishes no
  property beyond their propositions and never licenses skipping a runtime
  check.

Generated functions have no evaluator step counter or depth guard. A finite
computation may therefore exhaust `eval` and succeed natively. Conversely,
host stack or allocation exhaustion can abort a process before a limit is
reported. Neither the evaluator's counters nor source termination bound
physical memory, machine instructions or elapsed time.

For example, let `f0()` return 1 and each successive function add the
results of two calls to its predecessor. The visit count for the body
at level `n` follows `C(0) = 1` and `C(n+1) = 2 C(n) + 5` (one
addition, two calls and two callee names in addition to the bodies).
At level 18 the body alone costs 1,572,859 visits. The native result is
262,144. The reference evaluator exhausts its budget, and a proof that
requires this computation fails to verify.

## Entry points and effects

Pure functions and proofs have no I/O or mutable state. They can trap.
The typechecker rejects `print` even in a skipped branch. A proof name
and an output-only `main` cannot be called or passed to a higher-order
function. The only permitted output effect is fixed by the hosted entry's
shape. No general effect inference or effect polymorphism is implemented.

| Request | Program observation after successful loading |
| --- | --- |
| `check` | Reports typechecking and verification. No entry is required. A proof may call a pure function named `main`. |
| `build` or hosted `emit-rust` | Requires a valid hosted entry and produces an artifact without invoking it. |
| `eval` | Computes the entry's output with the bounded reference path. A pure trap or limit produces a diagnostic and failure. |
| `run` or running the built executable | Executes the native hosted entry. `run` first builds the executable. |
| `object` or `emit-rust --freestanding` | Emits a library without invoking a function. No entry is required. Output-only `main` is rejected. |

Assuming successful I/O, a hosted numeric `main() -> u32` evaluates its body
in an empty local environment. On success the wrapper prints the unsigned
decimal value followed by LF. Calling the same pure function from source
returns the number without printing. For `main() -> unit` the entire body
must be `print("literal")` after grouping removal. Emit the decoded UTF-8
bytes once, including embedded zeros, without adding a newline. The reference
path obtains those bytes directly. Both successful hosted forms exit with
status 0. No source operation reads input.

A hosted native trap writes its site and failure class to stderr and exits
with status 1 before any result bytes are printed. The reference path can
include more detail, such as the offending index. Both zero-divisor operators
report `division by zero`. Compiler diagnostics, proof reports and artifact
writes are effects of the tool. Their text is separate from program output.

The generated hosted wrapper flushes stdout. Explicit write or flush errors
can leave partial output and cause failure. Rust formatting or diagnostic
writes can themselves panic. No atomic output, delivery on I/O failure or
recovery from process failure is guaranteed.

### Native memory and trap boundary

The [backend](../src/backend.rs) binds operands to temporaries and checks
the divisor or index before the corresponding operation. For `get` it checks
the immutable `u32` index against the exact length before casting to `usize`
and performing Rust `get_unchecked`. The in-range index must survive the
cast, the array must be live and initialized, and the guard must dominate
the read. The reference evaluator uses a checked vector read and converts
the index to `usize` first. The tested host represents every `u32` index
exactly. No claim is made for hosts with narrower indices.

Freestanding code transfers control to `veyra_trap(line: u32, column: u32)`.
The observation ends at that transfer. The ABI carries neither the trap kind
nor a filename. A handler may halt or spin and must never return or unwind.
The emitter writes coordinates as `u32` literals. A larger source coordinate
can make the generated Rust fail to compile. There is no wide-site ABI here.

The [embedding contract](freestanding.md#embedding-contract) requires a
valid stack, correct calling conventions, valid initialized arguments and
live, correctly typed function pointers. A foreign callback can introduce
effects, diverge or violate those requirements. The source rules apply
only to calls with Veyra-compatible behavior. The compiler cannot
validate arbitrary native callers.

## Worked example

```veyra
fn bump(b: [u8;2]) -> [u8;2] { [get(b, 0) + 1u8, get(b, 1)] }
fn twice(f: fn([u8;2])->[u8;2], b: [u8;2]) -> [u8;2] { f(f(b)) }
proof wraps(x: u8) { get(bump([x, 7u8]), 0) - 1u8 == x }
fn main() -> u32 {
    let original = [255u8, 7u8];
    let changed = twice(bump, original);
    if get(original, 0) == 255u8 && get(changed, 0) == 1u8 {
        42
    } else {
        1 / 0
    }
}
```

Verification checks 256 cases. The two calls produce first bytes 0 then 1,
leaving `original` intact. Both comparisons succeed, so the division never
runs. Hosted execution writes the three bytes `34 32 0A` in hexadecimal.
The proof checks only the stated property of `bump`.

## Checks and limitations

[Compiler tests](../tests/compiler.rs) exercise this example, competing
traps, budget boundaries, native execution beyond the evaluator budget,
proof failure and erasure, and exact output. On Linux x86-64 they also
check the size and alignment of all 256 emitted buffer types and the
coordinates delivered to the freestanding trap handler.
The [frontend tests](../tests/frontend.rs) cover the separate typing rules.

This is a specification with executable examples. Open obligations include
frontend soundness, termination, exact refinement of all evaluator outcomes
and budgets, proof enumeration and erasure correctness, and preservation of
values, trap sites and effects through emitted Rust and machine code.
Absence of Rust panics and undefined behavior is unproved. The compiler
trusts the invariants of the typed tree produced by loading source. See
[checked programs in the Rust API](proofs-and-native.md#checked-programs-in-the-rust-api)
for the public boundary and low-level evaluation preconditions.

These results depend on the [trusted implementation](design.md#verification-and-trust),
Rust libraries, rustc, LLVM, linker, ABI, platform and embedding code.
They establish no general memory-safety proof, kernel readiness, bound on
resource use or guarantee for a different target.
