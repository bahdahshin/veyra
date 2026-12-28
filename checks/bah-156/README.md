# Require CUDA round trips on a manually dispatched GPU job

Dispatch the CUDA workflow on main with an isolated ephemeral Linux x86-64 runner labeled veyra-cuda, an SM70+ GPU, libcuda, nvidia-smi, libblas.so.3 with CBLAS and pinned rustup. Restrict that runner to trusted workflows. GPU_REQUIRED=1 makes missing prerequisites a failure. The 131-lane add accepts two contiguous little-endian u32 arrays and returns one. The dense launch consumes contiguous f32 x[3,2], w[2,5], bias[5] and returns 15 values. Both use private synchronous copies. The host owns storage throughout. No device pointer escapes the context. The extra 64 words catch writes into the inactive tail.

A third-party BLAS routine produces the dense input. Compare after synchronization with absolute and relative tolerances of 1e-5, rejecting nonfinite values. The job also runs the external process exchange. Local validation covered host checks and object compilation only. No NVIDIA hardware was available. Runner registration and a real hardware result remain pending.

From a clean checkout use the pinned compiler and run `./dev build --offline --locked`, then `checks/bah-156/run` from the project root.
