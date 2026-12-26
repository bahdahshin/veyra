# Check nested callback ABI types for every buffer width

[BAH-10](https://linear.app/bahdahshin/issue/BAH-10) · Run `checks/bah-10/run` from the repository root.

Here the only occurrence of each buffer type is beneath two levels
of function type. The source passes a transform through unchanged.
The transform consumes a reader and returns a writer. This exercises
recursive discovery and rendering of function parameters and results,
including every permitted buffer size.

For each emission mode, require the exact ordered set of declarations.
Append independently constructed Rust function pointer contracts and
ask rustc to typecheck the combined module. Changing the last reader's
Boolean parameter to a byte must cause a type mismatch. Even though both
fit one byte, their valid value sets differ.

This checks source-level signature compatibility under rustc typing.
Physical argument-passing conventions, arbitrary nesting and external
callers' obligations remain separate from the [layout argument](../../docs/o5.md).
