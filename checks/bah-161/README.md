# CUDA evidence contract

After `./dev build --offline --locked`, run
`GPU_REQUIRED=1 checks/bah-161/run /new/evidence/path` on a clean supported host.
Use a fresh directory for each run. Keep both independent runs and their
workflow links with the commit and hardware/software profile. Inspect failures
even if other suites pass. The log gate catches early return or accidental CPU
fallback. Only actual trusted hardware runs count as evidence. Local
`checks/bah-161/test` checks policy with synthetic text.

| Suite | What runs on device | Host responsibility |
| --- | --- | --- |
| 156 | Hand-written SM70 PTX vy_add (3 × 64) and vy_linear (1 × 64) | Rust checks the admitted Veyra add source, exchanges packed tensors, calls BLAS and checks the results |
| 157 | The same linear PTX for forward and tiled products | Veyra reverse gate compiled to CPU code, seeded Rust trainer, reduction across tiles and weight updates |
| 158 | CUDA copies and cuBLAS matrix, dot and vector operations | Rust times synchronized work, checks CPU references and updates a scalar |

Report correctness separately from timing. Compare all integer lanes exactly.
For finite floats require absolute error at most 1e-5 + 1e-5 × abs(reference).
An unsupported device or missing run remains unvalidated. These fixtures do
not establish a general GPU compiler, gradient transform or performance claim.
