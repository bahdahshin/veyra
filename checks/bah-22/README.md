# Compare tracked lexer and CLI primitives with the original source

Establish a fail-closed correspondence check for the complete tracked lexer prefix and CLI alias predicate between the original tracked Veyra commit and this revision. Detect even a one-token edit. This is a new comparison between available Git trees. There is no recovered historical IR or before-directory.

## Relational argument

For the lexer prefix, compare imports, token and diagnostic constructors, lexical helpers, the whole scan loop and string decoder up to the Type declaration. For the alias predicate include the full body and both conditional compilation branches. Check that its Path and fs imports agree. Reject an extraction with absent delimiters, duplicate functions or a truncated body.

Under identical external operations and type meanings, identical syntax gives an identity simulation. Pair each control point with itself and each live local with the corresponding equal value. Equal branch conditions choose the same successor. For a library call the simulation needs equal arguments, matching state transitions and the same outcome, including error, panic and drop paths. Apply induction to finite execution prefixes, preserving each local update and call return. For same_file this requires the same target configuration and timing of filesystem observations. Compiler options, allocator success, resource limits and platform effects remain assumptions.

This syntactic argument covers the selected tracked routines only. It does not imply equality of the changed CLI, different core library implementations, or unstructured IR translations. Any future difference requires new evidence. Run from a full clone.

Run `./dev build --offline --locked` then `checks/bah-22/run` at the checkout root with the pinned Rust tools on PATH.
