# Provide byte classification and decimal decoding for freestanding programs

Add a two-digit decimal parser with a sentinel outside the output range. Check all byte pairs against the digit predicates, replay the proof and compile in both modes.

Run `./dev build --offline --locked` then `checks/bah-42/advance/run` from the repository root with pinned Rust tools on PATH.

This library uses ASCII and fixed pairs. Its sentinel is safe only for the range 0 through 99.
