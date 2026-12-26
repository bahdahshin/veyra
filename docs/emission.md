# Determinism and target assumptions

For a fixed compiler revision, source bytes and emission mode, require
byte-identical generated Rust across invocations and source locations.
Neither input paths, wall time, random map order nor the output filename
are part of the generated text. Line and column literals identify trap
sites, so whitespace edits may change the output. Reordering definitions
can change temporary numbering and declaration order.

The emitter collects required buffer lengths in an ordered set, emits
types by ascending numeric length and emits ordinary functions in source
order. One generator per call starts temporary numbering at zero.
Function names, parameters and buffer types use common spelling helpers
for both definitions and references. Prefixing global names isolates Rust
keywords and split namespaces prevent collisions with local temporaries.
The typed frontend restricts source names to ASCII identifiers.

## Scope of portability

- Hosted code requires Rust 2021, std, a host linker, and process and
  output services. Pure computations use fixed-width arithmetic and
  explicit traps. A zero divisor and a failed index check are observable.
- Freestanding output uses no_std with a host-target object, static
  relocation, no red zone and abort-on-panic. Supply a nonreturning trap
  and all [target-specific helpers](freestanding.md). No general kernel
  target or cross-compilation interface is implied.
- Both modes rely on the target C calling convention, valid Rust Boolean
  representations and function pointers, and repr(C) byte buffers.
  Validate caller layout and calling convention per target. The current
  native integration evidence covers Linux x86-64. The same generated
  Rust does not establish equal machine code across toolchains or targets.

Run `./dev test --offline --test compiler determinism` to compare separate
CLI processes and fresh output locations against the API for both modes.
Before supporting a new target, compare native and reference outputs,
verify the ABI harness and trap contract, and inspect required helpers.
See [release builds](releases.md) for the separate compiler binary test.
