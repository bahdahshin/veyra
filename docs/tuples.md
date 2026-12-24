# Assignment enumeration in the proof verifier

For one well-typed proof, assume distinct parameter names, each of type
`bool` or `u8`, and a product of at most 65,536 cases. On normal execution
the [visitor](../src/lib.rs) must present assignments to the evaluator
exactly once in [declaration order](execution.md#bounded-evaluation-and-proofs),
first parameter outermost, stopping at the first failure. Every invocation
starts with zero steps. Only complete success yields a count for the proof.

## Ordinal argument

Number the empty tuple 0. It is the sole assignment for no parameters.
Appending a parameter of size r to a list with P assignments replaces each
old leaf of rank p by a loop over x from 0 through r − 1. The new rank is
`p * r + x`. The last parameter therefore changes fastest.

[The Z3 model](../proofs/tuples.smt2) checks the induction step for both
radices, all prefix sizes from 1 through 65,536, arbitrary pairs of
assignments and arbitrary ordinals in the extended product. Division and
remainder invert the rank in both directions. Strict lexicographic order
agrees with rank order. The first and last ranks are 0 and P×r − 1, and
each increment, including a carry, advances by one. Together with the
empty product this yields a bijection for every legal signature.

The typechecker starts at one and checks the cap after each multiplication.
Even the first oversized product is at most 65,536 × 256, within i32.
The model checks the intermediate bound and exact admission thresholds.
The visitor's successful leaf count also fits u64.

## Connection to Rust

At entry to recursive visit at index k the first k parameter names hold
their assigned prefix. Later keys may still contain values from a previous
iteration. Inserting the kth name leaves the earlier keys unchanged by
distinctness. Every later key is overwritten before reaching the evaluator,
which takes a shared map reference. Each descent increases k until the
parameter list ends. Thus the loops implement the extension above.

Each successful subtree returns before the parent takes the next value.
An evaluation error propagates through `?`. A false result returns an error before
the count increment. In either case the recursive calls propagate the error
before another iteration or report. Inductively the count after any
successful prefix is its length. This argument assumes the usual Rust
range, map and error semantics and sufficient host resources.

## Reproduction and limits

- Run `scripts/check-tuples` with local Z3. The check requires feasible
  maximum domains for each radix and an unsatisfiable violation query.
  Two deliberate changes must yield counterexamples.
- Run `./dev test --offline --locked --lib o4::`. The [unit tests](../src/o4.rs)
  enumerate ordered compositions of up to 16 bits with parts 1 and 8.
  There are 17 Boolean-only signatures, 45 with one byte and 1 with two
  bytes. The binary tree of legal signatures has 63 nodes and 64 first
  oversized children. All those children must fail before evaluation.
- For each legal signature a constant true body with a one-step budget
  runs through the public verifier. At each root evaluation a test-only
  observer unpacks the next ordinal from low bits to high, checking the
  actual named bindings, map size and initial step count. It checks
  1,245,439 visits in total and compares each report with the exact size.
  Separate false, trap and budget cases must stop on visit 257, immediately
  after the byte carries into the Boolean.

Z3 proves arithmetic properties of the model. The connection to the Rust
loops is a source argument supported by exhaustive signature and assignment
checks for the specified body and names. The failure probes cover one carry
boundary. Evaluator correctness for arbitrary bodies, type soundness and
native code generation remain outside this component.
