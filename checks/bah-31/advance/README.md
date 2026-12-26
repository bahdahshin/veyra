# Check linked bcmp at every overlapping displacement used by expect

Compare native bcmp with a scalar byte oracle for all expect literal widths and overlapping left/right offsets. Exercise every replacement byte at each position in either operand, including identical slices. Check the linked executable imports bcmp.

This tests the linked host implementation and does not prove its internal paths or transfer results to another libc. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-31/advance/run`.
