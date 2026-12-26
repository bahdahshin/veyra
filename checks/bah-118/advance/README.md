# Typecheck a versioned freestanding Rust caller contract before linking

Compile the generated library for the host and optionally the installed bare-metal target. Typecheck a no_std v1 consumer against all five exported signatures. Reject callback width, calling convention and scalar result mutations with E0308. Record imports, section locations and export symbols.

This version describes the checked example only. It does not stabilize arbitrary Veyra signatures or guarantee stack depth. Cross compilation is skipped when target core is absent.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-118/advance/run`.
