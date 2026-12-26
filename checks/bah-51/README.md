# Add Veyra formatting, Vim syntax and typed symbol lookup

Compile edit.rs with the command in run. Use `edit format FILE` for a source-preserving indentation pass on parseable files. Filter a Vim buffer with `:%!edit format %` only on saved, parseable input after retaining a backup. Formatting changes leading whitespace and line endings. Keep the old source for replay until certificates are regenerated. It does not reflow expressions or edit files in place.

For highlighting run `:source checks/bah-51/veyra.vim` in a Veyra buffer. Generate a Vim tag file with `edit tags file.vy > tags`. Use :tag to jump to a definition, CTRL-X CTRL-] for tag completion and :tselect to inspect signature fields. The tagger typechecks the whole source but does not evaluate proofs. Tag paths omit tabs, newlines and control characters. Navigation is file-level and does not support local variables.

A future language server should maintain versioned in-memory documents, emit only diagnostics for the current revision and convert byte columns to negotiated editor offsets. Reuse these queries, but keep proof execution opt-in so typing does not launch exhaustive enumeration.

From the repository root, run `./dev build --offline --locked` then `checks/bah-51/run` with the pinned Rust toolchain on PATH.
