# Observe slice copy ownership and deallocation layouts for String clones

Track deallocation through a forwarding Rust global allocator. Exercise 1 through 4096 bytes with spare capacity, mutate a cloned byte, drop either side first, and require each release layout to use its own capacity with byte alignment.

Finite observations assume System allocation succeeds. The watcher records the first matching release and does not establish allocator correctness. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-32/advance/run`.
