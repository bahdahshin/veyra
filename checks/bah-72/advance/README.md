# Audit the tracked verification suite in a fresh Git export

Verify that every obligation has an executable runner in the index and a clean archive. Reject missing modes, symlinks and untracked check inputs, including ignored files. Exercise a lost executable bit in a temporary index. Historical recovery stays in scripts/check-recovery.

From the project root run `./dev build --offline --locked` and `checks/bah-72/advance/run` with the pinned tools on PATH.
