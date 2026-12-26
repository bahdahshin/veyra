# Prove midpoint bounds and strict interval progress for every u32 endpoint

Use bit-vector reasoning to check a reusable lower-midpoint calculation and both shrinking search intervals. Require a counterexample for the tempting wrapping average.

Run `./dev build --offline --locked` then `checks/bah-90/advance/run` from the repository root with pinned Rust tools on PATH.

Requires local Z3. This checks unsigned arithmetic under ordered endpoints and assumes the stated lowering. It does not add a theorem to the finite checker.
