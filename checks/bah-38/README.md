# Compile ordered source units as one checked Veyra program

Compile units.rs using the rustc invocation in run. Use `units lib.vy more.vy entry.vy > combined.vy` and check the exit status before passing the result to Veyra check, run, object or certify. The input list is the explicit dependency order. Each unit must parse in isolation, preventing tokens, comments or open declarations from crossing boundaries. One appended LF after each file separates terminal comments. Includes are never inferred from the filesystem.

All files share the existing ordered namespace. The whole concatenation is checked, including unused proofs. A diagnostic on a declaration refers to its original unit and local line. The combined bytes are the standalone compilation input and must be preserved for replay. Unit paths and partitioning are not authenticated by existing certificates. This driver is a first whole-program source composition mode. Named imports, qualified symbols, package manifests and separate object linking remain future work.

From the repository root, run `./dev build --offline --locked` then `checks/bah-38/run` with the pinned Rust toolchain on PATH.
