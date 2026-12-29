# Offline compiler witness comparison

On Linux x86-64 with the repository toolchain, binutils and Z3 on PATH,
run checks/bah-178/replay from a clean tracked checkout. It creates
target/compiler-replay and refuses to overwrite an earlier report.
The independent CI job records tool identities, input hashes, theorem
scope, dependency graph and logs. This report deliberately carries no
native executables or distribution authorization.

Compare debug and optimized builds of the actual compiler on one
immutable fixture. Verify all 260 certificate cases, exact adapter
arguments and input, linked bytes and observed stdout. Require matching
nonempty source and all eleven projections. Remove and perturb each
field independently to check the comparator. The original BAH-131
O5 through O8 projections are textual audit aids only. Success means
agreement for this fixture, subject to the BAH-164 premises. It does
not imply universal phase correctness or independent human review.

A second reviewer should replay the recorded commit on a clean host,
compare tool identities and field digests, investigate differences and
record the reviewer, date, commit, assumptions and findings in BAH-178.
No machine or author self-review supplies that evidence.
