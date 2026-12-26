# Check Unicode escape refinement across the surrogate ranges

For every UTF-16 surrogate, reject a lone escape, a reversed pair and a non-surrogate second escape after a high surrogate. Pair each half with both opposite endpoints and compare decoded print syntax with scalar arithmetic. Also check every ASCII control escape. This isolates literal parsing from arbitrary grammar refinement.

From the repository root run `./dev build --offline --locked` then `checks/bah-6/advance/run` with the pinned Rust tools on PATH.
