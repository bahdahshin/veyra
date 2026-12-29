# Conditional compiler claims v1 (open)

Fix Veyra 0.0.2 with rustc 1.100.1 on x86_64-unknown-linux-gnu and
the Rust backend. For **all** byte strings S, normalized invocations Q
(command, mode, source and output paths, flags), environments E (compiler
and tool bytes, target, filesystem, budgets), initial states M (memory,
stack, streams, existing files), and external traces X satisfying the
premises below, actual execution must refine the following relation.
Success requires enough resources for every step. Any executed prefix
must respect checks and publication order even on resource failure.
A host crash can leave temporary files or an interrupted publication
with indeterminate acknowledgment. It cannot certify a proposition.

* check, including JSON diagnostics and proof feedback, succeeds only
  after UTF-8 decoding, parsing, binding, typechecking every branch,
  target checks when requested and a true result for every tuple on the
  same tree. Invalid input, first counterexample, proof trap and exhausted
  budget are distinct non-success outcomes. For sufficient resources
  and successful I/O these judgments determine the outcome in both
  directions. Diagnostics may include environmental path details.
* certify creates a new transcript of successful case costs. A write
  failure may leave an invalid prefix. replay and check --replay-cache
  may accept only after exact source comparison and full re-evaluation
  with exact costs and end-of-input. Cache misses may recompute from S.
* eval returns the exact bytes for main or the first trap or evaluation
  limit, according to docs/execution.md and docs/finite-logic.md.
  Observation includes stream, order, bytes, exit status and trap site.
* emit-rust, build and run require successful checking. Hosted execution
  on admissible X must preserve output, value and first trap (including
  line and column) without evaluator fuel. I/O failure is a separate
  environmental outcome. Generated machine bytes need not be unique.
* object and freestanding emit-rust forbid output. For every ABI-valid
  argument, valid buffer and total conforming callback, exported calls
  preserve by-value results and effects or invoke the nonreturning trap
  with the original site. No claim for invalid callers or other targets.
* Publication success identifies the exact successful adapter output.
  Failure never authorizes executing a prior file. Until the rename
  commits, the prior destination must be unchanged. run executes only
  a newly successful build. No claim of crash durability.

Help and version report metadata only. Experimental dense, GPU execution,
future LLVM profiles, editor tools, development launchers and arbitrary
library API invocation are outside this CLI theorem. In particular an
isolated verify slice is not an emission capability.

## Witness and assumptions

Use the following immutable records. All fields denote full values, with
byte comparisons for serialized fields. Hashes are transport aids only.
Every extension retains S,Q,E,M,X and must equal each predecessor on every
shared field. Missing fields fail composition. Use an explicit absent tag
for stages outside a profile, never an empty success witness.

|Stage|New fields and required invariant|
|---|---|
|O1|tokens, spans, parsed tree matching S|
|O2|bindings, types on that same tree|
|O3|ordered values, steps, first fault per environment on O2|
|O4|ordered tuples, costs and verdict on O2 using O3|
|O5|ABI layouts and represented values for authorized O2|
|O7|guarded partial primitive schedules for O5|
|O8|branch and call schedules on O5 and O7|
|O6|expression relation on O5 using O7 and O8 as local lemmas|
|O9|serialized source including wrappers for O6|
|O10|adapter argv, exact generated input, output bytes and destination|
|O11|linked image, relocations, caller state and observed trace|

O6, O7 and O8 require joint induction on evaluation derivations. The
dependency list records their interfaces, not an induction proof.

R = valid Rust execution, library contracts, sufficient memory and stack.
F = stable private directories, no interfering writers, atomic same-directory
rename and documented OS stream behavior. T = pinned rustc and linker
preserve valid Rust executions. H = compliant Linux SysV ABI, CPU, loader,
callbacks, stack, helpers and trap handler. Every row additionally trusts
the checker implementation and its host. These are proposed external
premises, pending independent review. No Veyra phase is assumed correct.

The matrix lists obligation, implementation, checker, dependency IDs,
premises, evidence class and remaining gap. An axiom is an external premise.
A proof requires a replayable derivation and checked premises. Exhaustion
covers only the stated finite set. Guards enforce conditions dynamically.
Tests report observed cases. No row currently establishes the full claim.
Run checks/bah-164/run after an offline build. Its allowlist rejects new
premises until the contract and checker are revised together.
