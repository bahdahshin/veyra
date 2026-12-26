# Check partial BTreeSet extraction and destructor ownership on panic

Inject a panic at every predicate visit during ordered extraction and compare survivors and destruction counts with a prefix model. Already yielded even keys leave the set. The current and unvisited keys stay owned by the set. Include the complete path and all lengths through 16. Assumes Rust unwinding and nonpanicking destructors.

From the repository root run `./dev build --offline --locked` then `checks/bah-18/advance/run` with the pinned Rust tools on PATH.
