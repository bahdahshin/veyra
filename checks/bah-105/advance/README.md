# Compile the CUDA dense fixture as a checked Veyra CPU oracle

Generate 15 typed Veyra outputs for the existing odd 3×2 by 2×5 matrix fixture with bias and ReLU. Check each output in a finite proof and compare replay, interpretation and native execution with an independent signed calculation.

Run `./dev build --offline --locked` then `checks/bah-105/advance/run` from the repository root with pinned Rust tools on PATH.

Inputs are the small integral f32 fixture values. Offsets keep intermediates nonnegative. This does not establish floating-point equivalence generally or execute a GPU.
