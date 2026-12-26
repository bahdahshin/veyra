# Verify a Veyra training trajectory and replay restored inference

Unroll four SGD updates for a one-weight model with two samples and a mean squared loss. Check each step with finite evidence, persist the trained parameter from native execution, reload and compare predictions with an independent Rust calculation.

Run `./dev build --offline --locked` then `checks/bah-114/advance/run` from the repository root with pinned Rust tools on PATH.

The seed fixes w=19. Inputs are both one, targets one and five. The gradient is 2(w−3) with learning rate 1/4 and exact updates on this path. This integer specialization does not implement general AD or GPU parity.
