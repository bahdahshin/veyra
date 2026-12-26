# Map generated Rust function ranges to source declaration spans

This sidecar generator takes one .vy source and emits TSV for the hosted backend or the freestanding backend with --object. Each row gives the symbol, first and last generated Rust line (inclusive), and the source identifier line and byte columns (start inclusive, end exclusive). Coordinates start at one. Match the rows only to Rust emitted by this compiler from these exact source bytes in the same mode. An erased proof or generated shim has no row. The tool uses verified declarations rather than scanning Veyra text for names. A missing or reordered generated declaration prevents publication of any rows.

Compile using the rustc command in run. Redirect the output to a new sidecar after checking the exit status. Pair this with the existing exact source line and column at native trap sites. On a source failure stop at the first diagnostic, retain the error location, publish no partial map and retry the entire edited snapshot. Source expressions outside those sites and optimized machine-PC ranges still need compiler debug metadata. No DWARF mapping or multi-error recovery is claimed.

From the repository root, run `./dev build --offline --locked` then `checks/bah-37/run` with the pinned Rust toolchain on PATH.
