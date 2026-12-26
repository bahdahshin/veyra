# Consume parser-owned definitions through annotation and verification

Introduce ParsedUnit and TypedUnit with private storage and read-only definition views. Use them in the phase adapter so it verifies the same annotated definitions without reparsing. No public constructor accepts arbitrary definitions. Keep the binding map outside the trusted verifier and continue using the typed AST as the IR.

From the project root run `./dev build --offline --locked` and `checks/bah-36/advance/run` with the pinned tools on PATH.
