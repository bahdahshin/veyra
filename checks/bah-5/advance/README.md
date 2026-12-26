# Compare certified and compiled execution across all byte inputs

Bind a single source to replay, evaluator, generated Rust, hosted binary and linked freestanding object. Check all 256 outputs against unsigned modular arithmetic, including wraparound. Mutate a constant to test stale evidence rejection. This assumes the host ABI and toolchain and covers one program.

From the repository root run `./dev build --offline --locked` then `checks/bah-5/advance/run` with the pinned Rust tools on PATH.
