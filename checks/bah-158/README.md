# Benchmark synchronized cuBLAS operations and validate slowdown detection

On an isolated CUDA 12 Linux runner with CBLAS and CUDA libraries on the linker search path, set GPU_REQUIRED=1 and run this check. Capture stdout with the device identity. It first runs BAH-115 then measures the same 33×33 f32 inputs via cuBLAS. Timings include host launch and synchronization. Transfers are separate. The scalar SGD step computes the matrix product, scales the derivative on device, reduces and updates a scalar on the host. Peak explicit allocation is exact. Library workspace and driver use are excluded from that count. Memory observations on the device include other processes.

For each operation the advisory limit is the median of seven batches plus the larger of six median absolute deviations and 10%. A deliberately delayed batch must exceed that limit. Local checks compiled the CUDA path and tested threshold controls. Device measurements, persistent target-specific baselines and a measured library workspace peak still require hardware.

From a clean checkout use the pinned compiler and run `./dev build --offline --locked`, then `checks/bah-158/run` from the project root.

## Comparing two clean hardware runs

Download two successful hardware workflow artifacts to separate directories.
Use distinct dispatches on the same dedicated GPU. Run with the pinned tools.

```sh
rustc --edition=2021 checks/bah-158/compare.rs -o /tmp/compare-cuda
/tmp/compare-cuda first second > comparison.tsv
```

Inspect the exit status. The comparison requires both success manifests,
the final output and cleanup marker, distinct run IDs, matching device UUID,
driver, compiler, benchmark sources, host model, CBLAS digest, runtime and
cuBLAS versions. It recomputes the batch statistics, requires the delayed
control to exceed each run's limit and compares each second median against
its first-run limit. A slowdown in any operation fails separately. Missing
or different profiles are unsupported until reviewed. Preserve the original
artifacts alongside this report. Review the clock and utilization traces,
versions, flags and noise before a PR records a baseline or replaces it.
Never promote a threshold automatically. No physical baseline exists here.

Cold startup spans runtime discovery through handle creation, explicit
allocations and synchronization. The end-to-end batch uploads the three
inputs then runs the scalar training step through the host update. It
excludes cold startup. Individual download timing covers the full product.
The sampled high-water value in the report covers the entire device over
all suites and includes driver, library and unrelated use. It does not
estimate cuBLAS workspace. Explicit allocation is reported independently.
