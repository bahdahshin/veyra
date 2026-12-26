# Report code and stack costs for by-value buffer widths

Measure function text bytes and static stack changes for freestanding buffer copies from one to 256 bytes. Publish the target and compiler identity with raw disassembly. Pushes and explicit stack reservations are a local lower bound on observed stack operations, excluding callees, alignment and implicit effects.

From the project root run `./dev build --offline --locked` and `checks/bah-62/advance/run` with the pinned tools on PATH.
