# Benchmark synchronized cuBLAS operations and validate slowdown detection

On an isolated CUDA 12 Linux runner with CBLAS and CUDA libraries on the linker search path, set GPU_REQUIRED=1 and run this check. Capture stdout with the device identity. It first runs BAH-115 then measures the same 33×33 f32 inputs via cuBLAS. Timings include host launch and synchronization. Transfers are separate. The scalar SGD step computes the matrix product, scales the derivative on device, reduces and updates a scalar on the host. Peak explicit allocation is exact. Library workspace and driver use are excluded from that count. Memory observations on the device include other processes.

For each operation the advisory limit is the median of seven batches plus the larger of six median absolute deviations and 10%. A deliberately delayed batch must exceed that limit. Local checks compiled the CUDA path and tested threshold controls. Device measurements, persistent target-specific baselines and a measured library workspace peak still require hardware.

From a clean checkout use the pinned compiler and run `./dev build --offline --locked`, then `checks/bah-158/run` from the project root.
