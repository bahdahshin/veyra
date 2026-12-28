# Exercise stale index evidence at a linked foreign caller boundary

Verify a finite index property, replay it, erase the proof and compare the emitted freestanding source byte for byte. A Rust caller supplies an index to the exported function, changes the index between calls through an opaque ABI boundary and requires the original source trap. Check a fresh valid access, invalid index and a restored index. Exhaustion at verification and a changed source must not provide evidence. Veyra currently has immutable buffers and no general mutation syntax. This exercises the actual embedding boundary with caller-owned state.

Run `./dev build --offline --locked` and `checks/bah-149/run` from the repository root with the pinned tools on PATH.
