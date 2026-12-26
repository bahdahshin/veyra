# Decode failed replay ranks into named proof assignments

Implement checked inverse mixed-radix ranking over typed proof binders. Recover names and values for a late failing tuple, including Boolean axes and a trap case. Cross-check with verifier failures.

Run `./dev build --offline --locked` then `checks/bah-92/advance/run` from the repository root with pinned Rust tools on PATH.

This Rust helper decodes a known proof and zero-based case from replay. Integration with CLI diagnostics and richer domains remains open.
