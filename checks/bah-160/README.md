# Compiler evidence index v1

Read checks/bah-164/README.md for the quantified profile, premises,
dependencies and open proof goals. After ./dev build --offline --locked
run checks/bah-160/run > target/compiler.tsv for the status report.
Checker and supplement numbers refer to checks/bah-N/run. BAH-171
adds a cross-cutting Rust ownership check. All universal results remain
open even when every negative control passes. No runner may promote
a row to proved on the basis of a hash, test or finite fixture.

For each rejected input exercise plain check, both JSON protocols,
both target checks, cached verification, certification, stale replay,
evaluation, execution, source emission and native generation. Detect
calls into the adapter even when they fail, check exit status and
compare existing files. This is scoped to a trusted directory and the
current Rust backend. See BAH-173 for later-stage failures.
