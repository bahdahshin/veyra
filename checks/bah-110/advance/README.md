# Accumulate reverse-mode gradients over shared dense expressions

Build a scalar tape for multiply, addition and ReLU. Share a weight and a broadcast bias over two samples and reuse each activation twice. Check the reduced objective against analytic and central-difference gradients.

Run `./dev build --offline --locked` then `checks/bah-110/advance/run` from the repository root with pinned Rust tools on PATH.

The Rust CPU tape stores forward f64 values, uses a zero derivative at the ReLU kink and supports only the enumerated operations. No Veyra compiler differentiation or GPU lowering.
