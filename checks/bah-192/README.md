# Single-host pilot

Run ./dev build --offline --locked then MEASURE_TO=/tmp/new-results
checks/bah-192/run with LLVM 19.1.7 and GNU time (override GNU_TIME
for a custom path). Without MEASURE_TO the runner compares builds in
two directories. Timings include fresh processes with warm filesystem
caches, CLI verification, startup and wall-clock measurement overhead.
Peak KiB is GNU time's maximum RSS, not summed process-tree memory.

Recorded on x86-64 Debian 13 with compiler 348c8f5, Rust 1.100.1 and
LLVM 19.1.7. Each workload has ten paired observations with alternating
order. Output is checked against eval. See samples.tsv and summary.
The fixture IR, relocatable object and executable each reproduced byte
for byte across paths. LLVM build medians exceeded Rust on all four
workloads. For buffer the medians were 230 ms and 116 ms respectively.
The current driver launches multiple version checks per compile. Profile
before changing the pipeline. Tiny executable timings include clock and
process launch overhead and do not measure kernel throughput.

Proposal for review on a dedicated runner: flag a median build time or
RSS increase above 15% versus an approved same-backend baseline on two
consecutive runs, and investigate any reproducibility failure immediately.
Do not promote on these shared-host results alone.
