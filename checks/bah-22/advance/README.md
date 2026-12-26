# Replay lexer results and alias observations across tracked revisions

Compile lexer and same_file directly from both pinned initial and current source. Compare every token or diagnostic across a finite UTF-8 corpus and check both predicates against an alias oracle on the same filesystem. The probe needs full Git history and stable Unix paths. This exercises actual library calls but does not establish general equivalence for changed code or imported IR.

From the repository root run `./dev build --offline --locked` then `checks/bah-22/advance/run` with the pinned Rust tools on PATH.
