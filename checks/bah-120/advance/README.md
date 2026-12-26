# Build a BIOS boot disk and check stack and trap delivery under QEMU

Add a BIOS sector loader with an identity map and long-mode transition. Build a freestanding guest that checks BSS, stack alignment and bounds, a stack canary, computation and trap coordinates before reporting success over the debug port. Validate both sectors and unresolved imports locally.

Local execution covered assembly, linking and disk checks with the host core. QEMU and bare-metal core were unavailable. Set REQUIRE_BOOT=1 to require both before accepting a run. The test uses emulated firmware and a fixed single-sector payload. It leaves interrupt handlers, physical hardware and stack high-water proofs open.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-120/advance/run`.
