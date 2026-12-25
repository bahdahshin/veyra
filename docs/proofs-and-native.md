# Veyra 0.0.2 proof foundations and native representation

This reference defines what a verified declaration means and what a native
caller can rely on when using the current backend. It uses the
[typing rules](grammar.md) and [execution rules](execution.md).
The source judgment, the checker that implements it and the correctness
of compilation are three separate questions.

## What a proof asserts

A declaration `proof p(x₁:T₁, …, xₙ:Tₙ) { e }` universally quantifies a
pure Boolean expression over a finite product. In the context of the
earlier ordinary functions D, define satisfaction by

```text
domain(bool) = {false, true}
domain(u8)   = {0, …, 255}
A            = domain(T₁) × … × domain(Tₙ)
D satisfies p  iff  for every a in A,
    E(D, [x₁ ↦ a₁, …, xₙ ↦ aₙ], e) = Return(true)
```

The empty product contains one empty assignment. The body must typecheck
as `bool` for the declared parameter types. It can compute with other
types, including `u32`, buffers and functions, but none of these is an
allowed binder type. Products above 65,536 assignments are rejected.

Truth uses the same machine arithmetic, scalar equality, strict calls,
short-circuiting and traps as ordinary code. For example, `x + 1u8 > x`
is false at 255. For a byte x, `x == 0u8 || x / x == 1u8` holds because
the zero case skips division. Reversing the operands traps at zero.
Boolean rewrites that change evaluation order can change verification.
A proof of a conditional property says nothing about the skipped
computation on inputs where the guard suffices.

### Decision procedure and trust

[Program::load](../src/lib.rs) checks the whole file's syntax and types,
then evaluates each proof declaration in order over every assignment
until failure. See [bounded evaluation](execution.md#bounded-evaluation-and-proofs)
for enumeration order, the fresh 1,000,000 visits per case and depth 768
limit. The CLI applies these rules before execution or emission.
The [assignment enumeration proof](tuples.md) covers the order and
completeness of the finite domains and states its implementation assumptions.

| Observation | Conclusion |
| --- | --- |
| Every case returns true | The checker reports this proposition verified under the trust assumptions below. |
| A case returns false | Its bindings refute the proposition. |
| A case traps | The required true return fails at those bindings. Verification stops with the trap site. |
| A limit or host failure interrupts checking | No verification result for that claim. Exhaustion alone cannot refute it. |
| No proof declarations | Typechecking alone supplies no user-specified correctness claim. |

There are no user axioms, admissions, induction rules, proof terms,
external solvers or assumed lemmas. The [finite replay kernel](finite-logic.md)
checks source-bound evidence separately. The intended soundness
argument requires that parsing and typing recover the intended program,
enumeration covers the entire product, and each successful bounded
evaluation agrees with source evaluation. Under those assumptions, every
assignment has a true return by exhaustion of the product. The converse
can fail at the checker limits even for a true proposition.

Trust includes the frontend, enumeration, evaluator, Rust libraries,
compiler used to build the checker and execution platform. The CLI
rechecks the current file on every request. A report for an earlier
definition gives no evidence about an edited one.

### Checked programs in the Rust API

Use `Program::load(source)` to obtain a checked snapshot. Both modes of
[backend::emit](../src/backend.rs) require a shared reference to that
snapshot. They cannot accept a definition list or verification reports.
Changing source requires loading it again. Existing snapshots retain their
original definitions, reports and behavior.

Safe clients can still inspect `p.defs`, `p.reports`, `p.entry()?.body` and
expression types. The wrappers expose shared views without mutable access
or public constructors. Code that used struct literals, destructured the
wrappers or moved fields out must instead load or parse source and borrow
or clone the data it needs. Detached copies cannot update a loaded program.

For frontend tooling, `parse` produces declarations and `typecheck` annotates
a mutable slice. Clients can still reorder or combine whole declarations.
Standalone `verify(&defs, limit)` therefore copies and typechecks the exact
slice before exhaustive evaluation. Its reports apply only to that input
and budget. Loading uses the same verification engine immediately after
typechecking, with the standard budget and no extra copy.

The low-level `Evaluator` assumes matching typed expressions, definitions
and bindings. Misuse can panic and cannot confer checked status. This
boundary relies on safe Rust and correct compiler internals. It supplies
no protection against unsafe forgery.

## Computation and erasure

Ordinary functions supply executable definitions, including any used only
inside a proposition. Calling one during checking evaluates its typed body.
A Boolean result in ordinary code remains runtime data. The special hosted
output entry is unavailable to proofs, as is `print` even in skipped code.

Proof declarations occupy definition names but introduce no callable
binding, assumption for later declarations, runtime argument or return
value. The [emitter](../src/backend.rs) skips them both when collecting
buffer types and when emitting functions. Reports stay in the tool.
Proof success never authorizes removal of a bounds or zero-divisor check.
A downstream optimizer may simplify operations when Rust semantics permit.

```veyra
fn bump(x: u8) -> u8 { x + 1u8 }
fn apply(flag: bool, b: [u8;2], f: fn(u8)->u8) -> [u8;2] {
    if flag { [f(get(b, 0)), get(b, 1)] } else { b }
}
fn main() -> u32 { 42 }
proof first(x: u8) {
    let extra = [x, 7u8, 9u8];
    get(apply(true, [get(extra, 0), 7u8], bump), 0) - 1u8 == x
}
```

The 256 cases establish the first-byte equation for this callback, flag
and second byte. They impose no requirement on other callbacks, the
second result byte or `main`. The three-byte buffer disappears with
`first`. The two-byte buffer remains in the signature of `apply`.

## Source and native observations

The following correspondence is the **required behavior of compilation**.
It remains unproved. Compare a successfully loaded source program with
its unmodified emitted code, compiled and linked successfully on a
compatible target. Assume sufficient resources, valid inputs, compatible
callbacks and successful I/O. For each pure call with related inputs,
compare the [source outcome](execution.md#outcomes-and-observations)
with the following observations.

* On return, the native value represents the source result according to
  the table below. For functions this means corresponding behavior on
  related arguments, recursively at their argument and result types.
  Addresses and physical copies are unobservable in source.
* The first required trap prevents further source computation. Hosted
  code reports the class and site on stderr and exits 1 without printing
  a result. Freestanding code transfers only the site to the handler.
  A proof-time trap instead prevents successful loading.
* An infinite source execution would require continued execution without
  a return or trap. The [termination argument](execution.md#termination-and-resource-limits)
  for closed programs is a sketch. A spinning trap handler is already
  past the source trap observation.

The hosted wrapper prints a numeric result as unsigned decimal plus LF,
or writes the output entry's literal UTF-8 bytes once without a suffix,
and exits 0 on success. A source call to numeric `main` returns its value
without printing. The native wrapper checks its final flush. The reference
CLI uses `write_all` without an explicit flush, so a delayed write failure
can go unreported. No failure-status equivalence is promised for failed I/O.

Native calls have no evaluator counters. Finite work may succeed natively
after `eval` would exhaust its budget. Host failures, panics and undefined
behavior supply no source result. Carrying a source claim to native calls
additionally trusts erasure, lowering, guarded unsafe reads, rustc, LLVM,
linker, ABI, hardware and embedding code. In particular, a verified claim
does not establish that its translation is correct or free of undefined
behavior.

## Representation and ABI

The following mapping describes Rust emitted by this version. Sizes and
alignments are in bytes. Source types provide no address or serialization
operations.

| Source | Native representation and caller obligations |
| --- | --- |
| `bool` | Rust `bool`, size and alignment 1. Only 0 and 1 are valid stored representations. Use the target Boolean ABI. |
| `u8` | Rust `u8`, size and alignment 1. All bit patterns valid. |
| `u32` | Rust `u32`, size 4. Alignment and byte order follow the target. |
| `[u8;N]` | `#[repr(C)]` struct `VyBufN` with one field `data: [u8; N]` at offset zero. Initialized bytes in index order, stride 1, size N and alignment 1 for 1 through 256. Passed and returned by value. |
| `fn(A,…)->R` | Non-null Rust `extern "C" fn` pointer with recursively mapped signature, no environment. Supply a live callable target with exactly the required ABI. Pointer layout is target dependent. |
| Output-only `unit` | Hosted helper returns Rust `()`. No general value, string ABI or freestanding output entry. |
| Proof | No native representation or symbol. |

The reference evaluator's scalar containers, vectors and definition indices
are internal. Never pass their storage to generated functions. Native
`get` checks the unsigned index before converting and reading. Agreement
with the reference path assumes its host `usize` can represent every
`u32` index. See the [local indexing proof](o7.md) for the emitted
guard, access preconditions and trap behavior.

The emitter defines `#[no_mangle] pub extern "C" fn vy_fn_<name>` for each
ordinary definition with parameters in declaration order. For example,
the object above exposes `vy_fn_apply` taking a Boolean, a two-byte struct
and a callback, returning that struct. The platform C ABI determines
registers, stack slots and any indirect aggregate passing. Use the same
target and compatible declarations on both sides. Avoid symbol collisions.
Final linking may discard unused symbols. There is no stable cross-version
ABI, portable wire format, fixed stack bound or function address identity
guarantee.

For [freestanding integration](freestanding.md#embedding-contract), provide
startup, a valid stack, required helpers and a non-returning, non-unwinding
`extern "C" fn veyra_trap(line: u32, column: u32) -> !` when referenced.
Coordinates are one-based and must fit in `u32`. The ABI omits filename
and failure class. Callbacks must respect validity, purity and the source
behavior being compared. Invalid values or incompatible calls may cause
native undefined behavior outside the source model.

## Evidence and limits

[Compiler tests](../tests/compiler.rs) check this example, proof erasure,
counterexamples, budgets, traps and output. Linux x86-64 tests check all
256 emitted buffer layouts in both modes and call the example object from
a separately compiled Rust caller. The [buffer representation proof](o5.md)
describes the layout model and the checks on generated constructors.
These tests exercise particular translations and
the installed host ABI. General checker soundness, native preservation,
memory safety and other targets remain open.
