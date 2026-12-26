# Performance budgets for a freestanding scalar component

For the [dispatch fixture](../benchmarks/budgets/dispatch.vy), use
`benchmarks/budgets/check` on x86-64 GNU/Linux with the pinned Rust
toolchain and GNU binutils. It checks the source proposition before
examining the freestanding object. Apply these limits only to this
fixture and profile. A new target or workload needs its own budget.

## Limits and measurements

| Resource | Review limit | Measured at 11d98a8 with Rust 1.100.1 |
| --- | ---: | ---: |
| GNU size text including read-only metadata | 128 bytes | 125 bytes |
| Writable static storage and BSS | 0 bytes | 0 bytes |
| Undefined helpers | 0 | 0 |
| Extra stack below function entry, excluding callback implementation | 16 bytes | 16 bytes maximum |
| Separate code for specialized fixed versus direct | 0 bytes | 0 bytes |

The 128-byte storage budget rounds the observed footprint to a small
power of two. The other limits prevent introducing a mutable runtime,
new linkage requirements or another stack slot. An exact instruction
check enforces the current stack analysis. Any changed bytes require
reinspection even if size is unchanged. These are component limits.
A host supplying arbitrary callbacks must budget for their effects,
alignment, locals and incoming return addresses separately.

The generic twice function saves one register, indirectly calls the
supplied function and then tail-jumps to it after restoring that
register. This costs eight bytes for the save and eight for the call
return address. Neither leaf uses stack storage. At the fixed call site
the optimizer reduces two applications of 3x + 1 to 9x + 4 modulo 256.
Both direct and fixed share the same six bytes, as checked by ELF
section, offset and size. The source proof covers all 256 input bytes.

## Timing review

Use a dedicated runner with fixed CPU policy, toolchain and workload.
Warm each variant once and alternate the baseline and proposed version
for five batches, recording one positive integer elapsed nanosecond count
per line in each file. Use identical iteration counts and validate all
outputs before considering timings. Run
`benchmarks/budgets/compare baseline.txt candidate.txt`. A median
increase strictly greater than 10 percent requires review. Exit 1 flags
a regression and invalid sample counts or values fail separately. Repeat
an alert on a second independent run before blocking a release. Apply
this provisional threshold separately to compilation and sustained
native execution. Recalibrate from repeated unchanged runs when moving
hardware. A noisy shared runner cannot authorize a speed claim.

A future zero-overhead claim must identify the exact alternative, input
domain, target, toolchain and observable cost. Require matching behavior
including failures, inspect linked output for hidden work and compare
peak live storage and representative runtime distributions. The aliasing
observation above concerns two functions in one object and one build.
It does not imply general specialization or identical call-site cost.
