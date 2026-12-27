# Finite proof logic and replay

Veyra 0.0.2 selects a finite, universally quantified fragment of
first-order logic over executable predicates. Higher-order functions
can compute inside a predicate. Quantification ranges only over Booleans
and bytes. This is a decision procedure for the successful finite
evaluations described below, subject to resource limits.

## Judgments and rules

Let D contain the earlier pure function definitions and Γ the distinct
typed binders of a proof. The [formation rules](grammar.md) establish
`D; Γ ⊢ e : bool`. Every function body and both branches of every
conditional must typecheck. No proof name enters D. The product A of
the binder domains has between 1 and 65,536 elements, including the
singleton empty tuple when Γ is empty.

Write `D; a ⊢ e ⇓ v @ k` for strict evaluation under assignment a
returning v after k expression visits. Use the [execution rules](execution.md)
for the result and evaluation order. The following rules define the
additional evidence.

* A literal, variable or function name costs one visit.
* An evaluated expression costs one plus the sum of the costs of exactly
  its evaluated children. A let extends the local environment only in its
  body. A conditional includes only the chosen branch. A short-circuit
  operator includes its right operand only when needed.
* A call includes the callee, arguments in order and body with fresh
  parameter bindings. The intrinsic `get` includes only the two arguments
  in addition to its own visit. Buffer construction includes all elements.
* No return judgment exists for a trap, output, step exhaustion or
  evaluation beyond depth 768 (root depth zero). A case starts with at
  most 1,000,000 visits. Every premise must succeed.

The only introduction rule for a declaration is finite universal
introduction. There is one evaluation premise per assignment.

```text
D; Γ ⊢ e : bool       A = domain(Γ)
for every i in [0, |A|), D; A[i] ⊢ e ⇓ true @ k[i]
------------------------------------------------------
D ⊢ proof (Γ) { e }    with evidence k
```

A file requires all declarations in source order. A proof-free file
has no claim to certify. There is no rule for introducing arbitrary
assumptions, admitting a goal, calling a proof or importing conclusions
from another file.

## Soundness and consistency

Interpret a declaration as [finite satisfaction](proofs-and-native.md).
For each rank, repeated division by the binder radices from right to
left recovers the unique tuple of remainders. Recombining the digits
in declaration order recovers the rank. Thus the replay loop includes
each tuple exactly once, with the last parameter varying fastest.

Induction on the evaluation derivation gives the cost rule. Leaves
consume one step. Each internal node consumes one before its premises,
which consume their own costs by induction. Untaken branches consume
nothing. Exact exhaustion at a true return witnesses that evaluation.
With the frontend and interpreter assumptions below, the introduction
rule therefore implies satisfaction. Every binder domain is nonempty,
so `false` has no derivation. Determinism prevents a predicate and its
pointwise negation from both deriving true on the same assignment.
Trapping expressions may leave both unverifiable. This is a semantic
consistency argument conditional on the rules being implemented correctly.

## Equality, normalization and contracts

Type equality is structural, including function parameter order, result
types and literal buffer lengths. No type depends on a runtime value.
There are no refinement types or proof-directed conversions. At term
level the checker needs only evaluation of closed instances to values.
It performs no symbolic normalization, function extensionality or
conversion by equations. Scalar equality compares values of the same
type. Wrapping, partial operations and short-circuit order are observable.

Express a contract as a separate proposition. For example,
`proof quotient(x:u8){x == 0u8 || x / x == 1u8}` checks the guard on
every byte and the division only for nonzero bytes. It gives callers
no implicit assumption and removes no runtime check.

## Replaying evidence

From a checkout, choose a fresh directory.

```sh
dir=$(mktemp -d)
./veyra certify examples/buffer.vy -o "$dir/buffer.vpc"
./veyra replay examples/buffer.vy "$dir/buffer.vpc"
```

The example has 260 cases across two declarations. Certification first
runs the ordinary checker. A second pass records reference evaluator
costs. The destination must be new. Discard partial files after I/O
failure. Certificates contain the full source, including comments.

The binary format has three consecutive fields.

1. ASCII `Veyra 0.0.2 finite-v1 N` followed by one LF, where N is the
   source byte length in decimal without leading zeros.
2. The exact N source bytes, preserving line endings.
3. One unsigned 64-bit little-endian visit count per assignment in
   declaration and rank order. No padding, terminator or trailing data.

For `proof p(){true}`, the sole count is 1. The checker derives lengths,
domains and required claims from the supplied source. It accepts no
certificate-supplied bindings, verdicts or limits. An independent
producer can construct evidence directly from these rules.

The [replay interpreter](../src/evidence/kernel.rs) checks exact costs
and results without invoking the producer, ordinary evaluator or native
backend. It shares parsing, typechecking and value representations with
the compiler and the rank decoder with the recording pass. Trust also
includes the replay driver, Rust toolchain, libraries and platform.
A successful replay checks the source claim, without authenticating
the author or proving compiler correctness. Replay cannot construct a
checked Program, authorize emission or bypass ordinary verification.

## Optional certificate replay

Run `veyra check FILE --replay-cache DIR` with an existing private directory.
The cache stores source and proof data. Every hit undergoes independent
replay. A missing entry is created only after verification and replay.
Corrupt entries fail the command. Remove the indicated file and rerun.
The build, run and emission commands always perform fresh verification.
