# Replay release caller and inlined cursor bytes from raw ELF sections

Extract the object containing pop. Read the four executable sections via objcopy and compare every recorded instruction at its byte offset without using disassembler text for the comparison. Also run relocation checks and reject a changed caller register and a truncated unwind path.

Assumes GNU ELF extraction and the recorded instruction boundaries. Unrecorded paths and universal decoder correctness remain open. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-34/advance/run`.
