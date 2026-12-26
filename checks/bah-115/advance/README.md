# Compare CPU tensor timings with a system CBLAS provider

Compare 33×33 f32 matmul, reduction and a scalar SGD update with CBLAS SGEMM and SDOT. Check results before timing and report seven samples, robust advisory thresholds, provider identity and process peak memory.

Run `./dev build --offline --locked` then `checks/bah-115/advance/run` from the repository root with pinned Rust tools on PATH.

Run with BLAS_REQUIRED=1 and a Linux LP64 CBLAS provider such as OpenBLAS. The benchmark identifies the loaded implementation by resolved path and digest. Synchronous host calls use one requested thread. A batch is 64 invocations after three warmups. Compare future same-host batch medians to the recorded median plus the greater of six median absolute deviations or ten percent. Recalibrate after hardware or provider changes. The peak RSS covers both paths together.

Local testing used Linux libblas.so.3. Provider optimizations vary by installation. GPU timings, transfers and durable thresholds on a pinned optimized runner remain open.
