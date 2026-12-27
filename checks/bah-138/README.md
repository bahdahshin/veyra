# Feed independently decoded caller stack operands into the cursor proof

Extract raw release ELF sections with objcopy. Independently decode the stack subtraction, destination displacement and receiver move for ty and expr. Feed the decoded frame and output operands into the existing solver model while retaining its original specification bounds. Require counterexamples for an overlapping output and wrong frame, and reject the wrong receiver. Check each inline increment sequence, the unsigned skip destination and the zero-capacity unwind edge from bytes.

The independent decoder covers only this instruction subset. It assumes the listed instruction boundaries and live, disjoint parser entry, layout, normal clone and ABI contracts. Library calls and arbitrary landing pads still need proof. This concerns the pinned current release only.

Run `./dev build --offline --locked` and `checks/bah-138/run` from the repository root with the pinned toolchain on PATH.
