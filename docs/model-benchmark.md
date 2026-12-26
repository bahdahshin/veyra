# Repairing Veyra programs with compiler feedback

Run `benchmarks/repair/score` with the repository Rust tools on x86-64
GNU/Linux. Stdout contains the scores. Stderr supplies actual compiler
feedback. Only run trusted submissions. This is an offline reference
evaluation, with no model or external service in the verifier.

## Protocol

Use a fresh conversation per task for new independent trials. Record
model identifier, sampling settings, date, compiler revision, exact prompts
and responses. Start with [the language guide](model-guide.md) and the
fixed obligations in the last two lines of each draft. Ask for one
implementation line for the specified function, followed by those two
lines unchanged. Preserve the file name and final newline. Keep the
first submission even when it fails. Supply only the original context,
submission and exact diagnostic or incorrect output for one repair.
Never select a best-of-many answer. Score missing responses as failures
in the study report. The local runner stops on missing required files
or modified tests to prevent reporting a malformed cohort.

| Task | Required behavior |
| --- | --- |
| byte | Increment a byte with wraparound |
| index | Choose 9 for true and 7 for false from a two-byte buffer |
| invert | Negate a Boolean |
| maximum | Return the larger of two bytes |
| ratio | Divide a byte by itself, returning one on zero |

Provide a directory relative to the repository root or an absolute path
to the scorer, with `draft/*.vy` for all tasks and `revision/*.vy` for
each failed draft. A pass requires an unchanged obligation and entry
point, a successful exhaustive check and exact evaluator output. The
runner does not assess style or the implementation strategy. For example,
a constant one satisfies the observable ratio contract. These predicates
are not a complete specification for every task.

## Development pilot

The Codex assistant authored the fixtures in one session, deliberately
including errors, ran Veyra at 11d98a8, then revised the failing first
lines using the reported diagnostics. This is a fixed regression corpus,
not a blind model comparison. The test checks how repair is measured.
It cannot estimate the probability of success on unseen programs.

| Task | Initial result | After one feedback round |
| --- | --- | --- |
| byte | u32 instead of u8 | Explicit byte suffix passes |
| index | u8 instead of u32 | Both index branches use u32 and pass |
| invert | Pass | No revision |
| maximum | Counterexample a=0, b=1 | Correct choice of operands passes |
| ratio | Division by zero at x=0 | Guarded expression passes |

Initial pass rate was 1/5. Conditional repair rate was 4/4 and final pass
rate was 5/5. Report all three numerators and denominators for each model
and keep trial cohorts separate. If all initial answers pass, conditional
repair is undefined. Compare with a matched no-feedback retry cohort
before attributing improvements to diagnostics.
