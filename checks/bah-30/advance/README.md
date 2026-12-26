# Check shared and overlapping expect arguments against the borrow checker

Compile the production expect method with overlapping shared views from a sibling token store. Exercise equality, mismatch, sticky EOF and preservation of the borrowed bytes after the cloned result drops. A second program must reject a view borrowed from the mutating parser itself.

Assumes safe Rust's borrow rules and standard String cloning. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-30/advance/run`.
