# Check dense tensor shapes before lowering a bounded fixture to Veyra

Carry dtype and device through a shape checker. Reject conflicting inner axes, unsupported devices, size overflow and bias mismatch. Lower exact positive integer inputs to Veyra dot products with clamped subtraction and compare all eight outputs with CpuF32.

Run `./dev build --offline --locked` then `checks/bah-113/advance/run` from the repository root with pinned Rust tools on PATH.

The adapter specializes a literal dense layer with bias −7 and ReLU. Dynamic shapes are validated in Rust. First-class tensor syntax, general f32 lowering and GPU dispatch are pending.
