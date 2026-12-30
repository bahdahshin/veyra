# BAH-197 · Checking pure annotations

Run `checks/bah-208/prove` with the tools in
[the replay guide](../bah-208/README.md) and a fresh output directory.
The formal job rechecks Typing and generated Units with coqchk.
`checks/bah-197/run` alone exercises only the Rust exporter.

## Results

* In [Typing.v](../../proofs/Typing.v), annotation_iff proves both
  directions for any height, scope and expression. Reconstructing the
  annotations succeeds with exactly the supplied output iff erasing it
  recovers the input and every node has a derivation. A successful
  derivation at a given height has unique annotations.
* Every conditional checks both branches. Let checks its value outside
  the new binding, forbids shadowing and extends only the body. Calls
  match ordered argument lists including higher-order function types.
  The root at depth zero is allowed 769 levels. The literal, buffer,
  pure operator and indexing rules check their respective constraints.
* A complete program derivation checks ordered environments, unique
  declaration names, parameter freshness, return types and binder
  bounds. Proof declarations do not extend the callable environment.
  For every admitted proof signature, admitted_replay_domain proves
  a product of at most 2^16 tuples with exhaustive, duplicate-free
  coverage in the order required by Replay.v.
* The exporter retains the pre-typecheck parse, runs Veyra's production
  typechecker on a clone, and exports both projections. Coq reconstructs
  each result from the pre-typecheck tree for seven pure examples plus
  the BAH-208 fixture. The runner requires rejection of an injected
  annotation mismatch with the original parse left intact.

## Scope

This checks the projected syntax of the supplied programs. The model
groups operators with equal typing rules, uses the reserved get form
without an annotated callee, and omits source positions. It assumes
parser-valid signatures, an injective name table, and faithful export.
It rejects the hosted print entry outside its pure scope. The model
does not establish parsing from bytes, error locations, correctness of
Rust's mutable task stack for all inputs, or semantic preservation of
the subsequent native compilation. Those remain open in BAH-169 and
BAH-160. No successful audit can bypass Veyra's verification.
