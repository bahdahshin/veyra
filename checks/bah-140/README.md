# Record the runtime comparison target and verify linked expect cleanup

Record the actual bcmp implementation selected for the probe by file digest, ELF build ID and offset relative to its loaded base. Require an exact match when replaying with REVIEWED_BCMP set to an independently retained manifest. Otherwise the output is an observation pending review. Check both overlapping directions and all equal and unequal byte positions at the lengths used by expect. Run the clone and transfer probe with normal return and panic after transfer. Verify the deallocation and unwind relocations and their conditional cleanup model.

This assumes a stable GNU/Linux loader and ordinary Rust allocation and unwind contracts. The manifest identifies the implementation used by the probe. The tests check observable equality and release behavior, not every internal library read or instruction. OOM, abort, foreign unwind and replacement of the process libraries during execution remain outside the claim.

Run `./dev build --offline --locked` and `checks/bah-140/run` from the repository root with the pinned toolchain on PATH.
