# Checked replay theorems for O3 and O4

This work narrows [BAH-208](https://linear.app/bahdahshin/issue/BAH-208)
under BAH-168. The model has proofs for arbitrary binder shapes, evaluation
trees and candidate cost lists. The model-to-Rust connection is tested on
production artifacts. Full implementation refinement remains open.

See also [the pure typing derivations](../bah-197/README.md) checked by the same formal job.

## Reproduction

Use x86-64 Linux, the repository Rust toolchain, GNU coreutils, Git and
Coq 8.20.1 with its standard library (Debian 13 package coq). Put rustc,
coqc and coqchk on PATH. From a clean checkout run the following command.
It requires a fresh output directory and performs no network operations.

```sh
checks/bah-208/prove target/replay-proof
(cd target/replay-proof && sha256sum -c SHA256SUMS)
```

The proof job checks the production mixed-radix implementation with
checks/bah-168/run over 63 admitted shapes, 1,245,439 ranks and 64 first
oversized extensions. It compares fresh and cached certificates for
examples/buffer.vy and laws.vy, rejects trailing cached data and checks
both exported certificates with Coq. A final case budget changed to zero
must independently fail Rust replay and the Coq computation. The script
checks assumption reports and runs coqchk over the proof libraries and
both generated witnesses. A missing checker or timeout fails this job.
The ordinary checks/bah-208/run only exercises the Rust integration.

## What is proved

| File | Result |
| --- | --- |
| proofs/Replay.v | Ranking and unranking are inverses on legal digits and ranks. Every legal tuple appears once, including the empty product. Recursive countdown succeeds exactly when the big-step semantics succeeds within fuel and leaves the predicted remainder. Acceptance checks one exact cost per scheduled case. The first failed check rejects every suffix. |
| proofs/Core.v | The modeled left-spine evaluator and the recursive rule agree for every pending continuation list and budget, including failure. A guarded byte read agrees with full-index list lookup. Short-circuited operands remain unvisited and division and remainder by zero cannot succeed. |
| proofs/Wire.v | Accepted bytes are the expected source prefix followed by exactly eight bytes per obligation. Every legal tuple evaluates to true at its recorded cost within bounds. Conversely, every nonempty admitted family satisfying the cost and truth conditions has an accepted transcript. For fixed inputs and declarations two accepted packets must coincide. Any byte change precludes acceptance even if all proposed costs are replaced. |
| proofs/Controls.v | Closed examples exercise invalid framing, a false last case, missing or extra costs, traps, case count, depth and fuel boundaries. |

Depth, cost, and domain bounds are parameters. The exporter instantiates
the depth limit at 768 and reads MAX_CASES and MAX_STEPS from Veyra.
The wire theorem concerns lists of byte values with an expected prefix
and fixed declarations. It does not infer the declarations from bytes.

## Trust boundary

The exporter consumes the production parse and typecheck results. It
serializes numeric identifiers, never source snippets as proof commands.
Its translation uses the earlier function index for function values,
explicit environments for bindings and continuations for ordered calls.
Proof binders appear in reverse declaration order so the rightmost varies
fastest. The exporter proposes costs from the packet, while Coq independently
reconstructs the packet from those costs and compares every byte. This
prevents a decoder error from authenticating different bytes within the
model. The file reader, translation of input bytes and AST, source header,
Rust operations and mapping of the Rust evaluator to this model are still
trusted for the fixture comparison. No compiler path accepts Coq output as
permission to skip verification.

The partial semantics collapses traps, excessive depth and fuel failures
to rejection. It does not prove diagnostic locations, first-trap messages
or filesystem behavior. Ordered calls are represented by continuations,
not a machine proof of Rust stack or heap safety. Cache uniqueness assumes
the same source, bounds and declarations. It does not prove cache I/O or
freshness. Independent review, frontend refinement, native generation,
publication and execution remain separate obligations under BAH-160.

The [GPU proof guide](../gpu-proof/README.md) describes the fixed PTX kernels checked in this job.
