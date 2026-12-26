# Round-trip a binary tensor from a separate process through the CUDA driver

Produce two 131-lane vectors outside the driver process. Validate the binary envelope, launch the checked Veyra add template and return synchronized output to the producer for lane-by-lane comparison. Require the odd dense fixture in hardware mode.

Run `./dev build --offline --locked` then `checks/bah-116/advance/run` from the repository root with pinned Rust tools on PATH.

Set GPU_REQUIRED=1 on an x86-64 CUDA runner. The producer exits before consumption and the consumer exits before validation. The private driver context synchronizes before readback. The hardware path requires nvidia-smi, both device kernels and exact little-endian u32 equality with wrapping arithmetic. Missing hardware fails the required run.

The local run verified host framing, rejection controls and CUDA object compilation. GPU execution was skipped without a driver. This tests process interoperability with copied tensors. Shared device pointers and third-party framework integration remain open.
