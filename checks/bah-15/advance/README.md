# Check publication alias rejection across every artifact mode

Test direct, normalized, hard-linked and symbolic aliases for both output spellings. Require byte preservation, diagnostic agreement and no compiler invocation. A different file containing identical bytes must still accept source emission. Linux paths are stable throughout each invocation. Concurrent mutation remains open.

From the repository root run `./dev build --offline --locked` then `checks/bah-15/advance/run` with the pinned Rust tools on PATH.
