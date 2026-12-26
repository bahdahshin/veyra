# Replay constructive witnesses for byte division and reject a forged remainder

Check quotient and remainder witnesses for all byte pairs. Exclude wraparound aliases with the canonical unsigned quotient and verify a broken witness fails without a certificate.

Run `./dev build --offline --locked` then `checks/bah-88/advance/run` from the repository root with pinned Rust tools on PATH.

These are constructive witnesses for one finite relation. There is no new quantifier syntax or extension of the proof kernel.
