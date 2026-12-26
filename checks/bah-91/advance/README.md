# Preserve runtime traps after a successful finite proof

Verify a guarded partial quotient over all bytes. Replay the certificate, compare emitted code with the proof erased, check the native divide trap, and require proof failure to block every emission path.

Run `./dev build --offline --locked` then `checks/bah-91/advance/run` from the repository root with pinned Rust tools on PATH.

This exercises guard preservation in an immutable program. Foreign effects and a general erasure argument remain open.
