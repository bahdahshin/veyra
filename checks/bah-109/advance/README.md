# Validate strided external tensor inputs before CUDA dispatch

Add a checked packer for padded and transposed f32 matrices. Reject wrong shapes, truncated buffers, size overflow and nonfinite lanes before the existing CUDA linear kernel. Verify padding never crosses the host boundary.

Run `./dev build --offline --locked` then `checks/bah-109/advance/run` from the repository root with pinned Rust tools on PATH.

Host data must be ready before packing. Strides count elements. Padding may be arbitrary. Each logical element is read once into packed storage before the driver receives it. The existing driver synchronizes the private context and copies back before return. Set GPU_REQUIRED=1 to compare all 15 device outputs.

The adapter accepts immutable host views for the fixed 3×2 by 2×5 profile. It copies elements to owned storage. The host checks and object compilation passed. Device execution was skipped because the CUDA driver was unavailable.
