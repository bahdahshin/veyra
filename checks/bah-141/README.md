# Inventory original verification inputs and reject incomplete historical cursor maps

Record the searched revision, whether history is shallow, candidate locations and the missing inputs for all eleven historical claims. A complete candidate must contain a checked before-tree bundle, toolchain, flags, object, trace and a distinct row per claim with frame, offset, caller and preconditions. The inventory never executes supplied code and never accepts a release manifest as historical proof.

Search at cc77817 found no tracked build/verification/refactor/before or verification/refactor-candidate tree in reachable history. No original bundle was supplied. This does not rule out external archives. The owner should decide whether to retain all eleven claims as blocked or retire the historical target. Retirement cannot count as proof. To review a recovered bundle, run checks/bah-141/inventory DIRECTORY, independently authenticate the origin and replay the original toolchain and traces against that object before changing any status.

Run `./dev build --offline --locked` and `checks/bah-141/run` from the repository root with the pinned toolchain on PATH.
