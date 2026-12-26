# Translate parser tail continuation to an explicit call-chain fold

Each empty call consumes two tokens, charges one operation and wraps the previous expression, preserving the callee origin. Check every chain length through the 257th operation before an additive continuation. Compare each shell of the parser tree and the exact first rejected token. This models syntactic control transfer before typechecking and leaves nonempty arguments and inference loops open.

From the repository root run `./dev build --offline --locked` then `checks/bah-19/advance/run` with the pinned Rust tools on PATH.
