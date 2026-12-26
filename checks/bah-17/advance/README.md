# Relate disjoint reborrows and moves to allocation-relative byte ranges

Enumerate all split points and nested suffix loans through length 32. Match initialized byte permissions with safe split_at_mut, pointer address offsets and the moved owning Vec. Check disjointness, mutation visibility and a deliberately overlapping range. An empty interval permits no byte access. The model assumes stable live allocation identity through moves and does not derive pointer provenance from numeric equality.

From the repository root run `./dev build --offline --locked` then `checks/bah-17/advance/run` with the pinned Rust tools on PATH.
