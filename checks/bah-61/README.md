# Verify release evidence against the checkout and review unsafe boundaries

Add a local verification tool for the existing Linux candidate format. It checks the exact artifact set, recomputes hashes and compares source evidence with an independently selected clean Git revision. It never executes the candidate. Include negative controls and a dependency policy check.

## Review of native assumptions

The generator's unchecked read follows evaluation of an immutable byte array and its u32 index. The guard compares that same local index with the declared constant length. A failed guard must diverge. The generated array has that length, and the supported 64-bit target represents every u32 as usize. Do not change the relationship between the guard, storage and index without updating the indexing proof. The release audit also depends on the existing indexing runner and native tests.

A freestanding caller must supply the declared C ABI, initialized buffers and valid non-null function pointers of the right signatures, honor call lifetimes and provide a trap routine that never returns or unwinds. The unsafe foreign call relies on the embedding program to uphold those facts. No unreviewed external dependency should enter the lock file. An intentional new dependency requires a separate license, origin and build-script review before updating the policy.

Run `checks/bah-61/verify build/veyra-...` from a trusted clean checkout of the expected commit. Trust the checkout, verification tools and a stable local directory. These hashes detect inconsistencies. Anyone able to replace both the artifact and checksum file can generate a new matching set. Authentication requires a separate trusted distribution channel.

Run `./dev build --offline --locked` then `checks/bah-61/run` at the checkout root with the pinned Rust tools on PATH.
