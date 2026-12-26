# Invalidate guarded access evidence on writes and foreign transitions

Model a checked index with a saved version and exact index. Invalidate on writes or unknown foreign effects, even after restoring the old value. Require fresh checks after exhaustion, stale evidence and traps.

Run `./dev build --offline --locked` then `checks/bah-123/advance/run` from the repository root with pinned Rust tools on PATH.

This is a reference transition model over an owned four-byte array. It assumes all mutations traverse the API. No Veyra guard is removed and no foreign code is executed.
