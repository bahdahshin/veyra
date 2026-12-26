# Verify every active lane and byte interval in the CUDA fixtures

Enumerate every thread in both fixed launches, compare each load and store footprint with its allocation, and require exactly one writer per output. Include wrong-grid and shifted-store controls.

Run `./dev build --offline --locked` then `checks/bah-111/advance/run` from the repository root with pinned Rust tools on PATH.

This is a finite Rust model tied to selected PTX tokens. It assumes aligned allocations, normal CUDA launch semantics and correct assembly. Hardware results and gradient parity are separate.
