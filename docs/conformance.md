# Veyra 0.0.2 evolution, limits and conformance

This policy applies to the implemented language. Version 0.0.2 is
unreleased. Identify a draft by its Git revision as well as its version.
There is no earlier released compatibility baseline, source version
directive or compiler switch for selecting an older language.

## Which rules apply

Use the documents at the claimed revision together.

- [Grammar, names and types](grammar.md) governs source acceptance.
- [Execution, memory and effects](execution.md) governs evaluation and
  observations. [Proof foundations and native representation](proofs-and-native.md)
  governs verification and the current native interface.
- The classification below determines which bounds apply across
  implementations. References to Rust routines and counters describe the
  reference implementation unless explicitly required here.

The [language guide](language.md) summarizes these rules. Examples, tests,
design notes and the requirements draft help explain them. If code or a test
disagrees with a rule, record a reproducer and resolve the discrepancy against
the rule. If two rules conflict, flag that case as unresolved until a reviewed
clarification and regression test settle it. Compiler behavior alone cannot
silently amend the specification.

## Compatibility and change review

A source-compatible successor must preserve every previously valid program's
binding, types, proof obligations and truth, and observable execution under
the same entry mode, inputs and target assumptions with sufficient resources.
Preserve traps, their order and sites, output bytes and termination behavior.
Keep invalid programs invalid in a mode claiming the old revision. A compiler
supporting several revisions must identify the selected one before checking.
Keep extensions opt-in and outside conformance runs.

Apply these rules to changes after a published baseline.

| Change | Version and review rule |
| --- | --- |
| Clarification, optimization or correction to existing specified behavior | Patch. Include a regression for a correction and disclose affected code, especially previously accepted unsound proofs. |
| Backward-compatible syntax, types or capabilities | Minor. Demonstrate that old valid code retains its meaning. Accepting a formerly invalid construct requires the new language mode. |
| Incompatible change | Major from 1.0 onward. Before 1.0 use a new minor version and explicitly mark it breaking. Give old and new examples, rationale and migration instructions. |

Reserving a previously valid identifier, changing wrapping to trapping or
reducing a language bound breaks compatibility. Allowing larger buffers
would expand the type system. Raising a parser budget only changes tool
capacity. Announce planned removals in advance and retain old behavior
through at least one published deprecation release. A correction that
restores an existing safety or proof rule need not retain a faulty behavior.

For each proposal, identify affected revisions and targets, classify the
change, update the relevant rules and [changelog](../CHANGELOG.md), and
add positive and negative cases. Run the previous corpus as well as new
cases and explain any changed result. Recheck claims from source and rebuild
artifacts when upgrading. Source compatibility gives no guarantee for
compiler APIs, diagnostic wording, emitted Rust, binary identity, object
linkage across versions or a particular toolchain. Document ABI changes
separately and rebuild callers and objects together.

## Limits

The numbers below are inclusive. Classify a limit by what it constrains,
even when two limits have the same number.

| Class | Current boundary | Consequence |
| --- | --- | --- |
| Language | `u8` literals 0–255 and `u32` literals 0–4,294,967,295, including unsuffixed integers in the latter range | Reject out-of-range literals. Addition, subtraction and multiplication wrap at the declared width. |
| Language | Buffer types and literals have 1–256 bytes. Indices are `u32`. | Reject invalid lengths. An evaluated index at least the length traps, even if known at compile time. |
| Language | Proof binders are only `bool` and `u8`. The full Cartesian product has at most 65,536 tuples, including one for zero binders. | Reject unsupported declarations before verification. Never truncate, sample or assume the excess cases. |
| Reference safeguard | Source depth 256, 256 bindings per block and 256 operations per expression chain | Follow the [parser counting rules](grammar.md#parser-side-conditions) to reproduce this frontend. These counters protect the implementation. |
| Reference safeguard | Type inference and evaluation depth 768 each, starting at zero | Inference counts recursive visits on the desugared tree. Evaluation includes called bodies and skips untaken branches. |
| Reference safeguard | 1,000,000 expression visits per proof tuple or pure reference entry evaluation | Reset between tuples. Check steps before depth. Native execution has no such counters. See [bounded evaluation](execution.md#bounded-evaluation-and-proofs). |
| Target or host constraint | Freestanding trap coordinates must fit in `u32`. Reference indexing assumes a host able to represent `u32` in `usize`. Stack, memory, output devices and linker capacity vary. | Disclose target restrictions and failures. Never silently truncate a site or index. No universal resource bound is promised. |

Other implementations may raise or remove safeguards, use different internal
accounting, or finish work for which the reference reports exhaustion.
To claim full support they must handle the reference range given sufficient
host resources. A lower configured ceiling must be disclosed as a restriction.
Changing safeguards requires boundary tests and a release note, including
the impact on previously checkable programs. Lowering supported capacity
is a compatibility regression for the tool even if the language is unchanged.

A safeguard refusal leaves the affected computation unresolved. A verifier
must withhold success and subsequent emission or execution. The current
frontend can report a safeguard through its usual error channel. Host
exhaustion can abort the process before a diagnostic. Neither event
establishes invalid syntax, falsity, a source trap or divergence.

## How to assess an implementation

State the compiler build, language revision, target and ABI, enabled modes,
safeguards, toolchain and trusted components. Apply the following checks
with valid embedding inputs, working I/O and sufficient resources.

1. **Core.** Accept legal UTF-8 programs including libraries without an
   entry. Reject malformed input, invalid scopes, types and effects.
   Preserve inferred types, evaluation order, strictness, value semantics,
   higher-order calls, arithmetic and first traps. Verify every declaration
   over the full domain before use. Distinguish a counterexample, a trapped
   case and exhaustion. A failed check must never publish a new executable
   or run the entry. Preserve proof erasure and dynamic safety checks.
2. **Hosted.** In addition to core, enforce entry shapes and reproduce
   [hosted observations](execution.md#entry-points-and-effects), including
   exact stdout, exit status and trap class and location. Compare any
   reference evaluator with native execution where both complete.
3. **Freestanding.** In addition to core, support entry-free libraries,
   reject hosted output, and test actual linked objects against the
   [native contract](proofs-and-native.md#representation-and-abi) for the
   declared target. Check symbols, scalar and aggregate layout, argument
   and result passing, callbacks and non-returning trap transfer. Report
   required external helpers.

An unqualified claim of full compiler conformance requires all three on
the declared target. Label narrower claims by scope. Different implementation
languages, intermediate forms, optimizations, diagnostic prose and CLI
spellings are allowed. A separate interpreter or Rust source emitter is
optional. Neither may bypass checking if provided.

### Reproducible checks

[Portable cases](../tests/conformance.tsv) contain three tab-separated
fields per row. Each source field is a complete single-line UTF-8 file.
Keep its escapes literally. Adapt the commands and diagnostics to the
compiler being assessed. The first two fields specify the expected outcome
and detail.

| Outcome | Detail |
| --- | --- |
| `reject` | First failing phase, either `parse` or `type` under the reference grammar. A fused frontend may report the equivalent violation. |
| `verify` | Exact assignment count for the single successful proof. |
| `false` | Counterexample binding. |
| `proof-trap` | Failing binding. Division by zero must trap during verification. |
| `output` | Hosted stdout in hexadecimal, status 0. |
| `trap` | Hosted failure class and one-based line and column, empty stdout and status 1. |

Run `./dev test --offline --locked` for the reference adapter and broader
[frontend](../tests/frontend.rs) and [compiler](../tests/compiler.rs)
suites. Include both sides of each limit, negative proofs, erasure,
competing traps and native integration in a conformance report. Record
expected and observed outcomes, failures, skipped cases and reasons.
A mismatch fails the affected claim. An untested target, skipped required
case or resource interruption leaves it unestablished. A passing sample
provides evidence only for exercised cases. The current raw-entry harness
covers Linux x86-64. No compiler has been certified by this document.

### Generated differential cases

Run `./dev test --offline --test conformance` to replay the fixed seed
corpus in [the generator](../tests/conformance.rs). It expands 256 typed
expression trees alongside an arithmetic oracle, checks malformed edits
and separates type failures from syntax failures. A second test batches
32 programs into one native execution, comparing each answer against
its oracle with a bounded sum of mismatch indicators. The grammar includes
both orders of higher-order composition, conditional selection, wrapping
arithmetic and guarded division. The seed range bounds this regression
suite only. It never replaces exhaustive proof enumeration.
