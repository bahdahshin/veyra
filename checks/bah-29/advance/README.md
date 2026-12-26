# Exercise lexer slice boundaries for every non-ASCII Unicode scalar

Drive the actual lexer with every non-ASCII scalar in three positions. Check byte-exact literal extraction, scalar-based columns after the closing quote, comment skipping through LF and rejection directly after an ASCII identifier. Compare against the scalar iterator rather than UTF-8 byte lengths.

Covers one scalar per position with a fixed context. String escape decoding and arbitrary concatenations are separate. The original instruction mapping remains unavailable. Results apply only to the pinned current x86-64 build.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-29/advance/run`.
