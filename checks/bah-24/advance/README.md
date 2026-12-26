# Connect the erased length bound to actual Token layout and allocation limits

Use Layout::array on the compiler Token type at the largest permitted vector length, one beyond, and usize::MAX. Check the emitted pop assumption and show that every initialized prefix of any legal capacity fits both the optimized length bound and the isize byte limit. A smaller modeled stride must expose a violation.

Assumes ordinary non-ZST Vec allocation and initialized length contracts. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-24/advance/run`.
