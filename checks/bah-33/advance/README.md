# Observe expect token allocation release through caller unwinding

Invoke production Parser::expect on a nonempty token, inject an unwind after successful ownership transfer and track the exact returned allocation through a forwarding allocator. Verify both normal and unwinding caller cleanup, then release original parser storage separately.

Covers caller unwind following a successful return. Panics inside formatting, OOM and foreign unwinding remain outside the probe. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-33/advance/run`.
