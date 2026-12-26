# Check empty byte views at every UTF-8 boundary and one-past positions

Enumerate every ordered range in a mixed-width string and compare checked str slicing with scalar boundaries. Validate zero-length slices, reserved empty storage, zero-capacity dangling sentinels and empty clones. Reject indexing into every empty view without dereferencing raw pointers.

Safe API checks assume Rust's allocation and slice contracts. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-26/advance/run`.
