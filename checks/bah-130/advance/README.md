# Generate and replay a versioned cursor evidence manifest

Generate a source and object digest manifest with compiler settings and all eleven cursor entries. Check pinned instruction landmarks and rerun caller, inlining and unwind checks. Replay by exact comparison with the regenerated manifest. Require rejection after mutation and removal.

Run with an optional prior manifest path to compare across builds. The digest is a consistency check rather than an authenticity guarantee. Four external or erased operations have no established instruction offset. All historical mappings remain unresolved.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-130/advance/run`.
