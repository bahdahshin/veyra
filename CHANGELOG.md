# Changes

## 0.0.2 — unreleased

- Build and compare clean release candidates with recorded provenance (BAH-68).
  The checkout launcher now requires Cargo and defaults to debug. Select an
  optimized build with `VEYRA_PROFILE=release`. Language behavior is unchanged.
- Protect checked programs and syntax trees against external construction and
  mutation. Recheck standalone verifier inputs (BAH-81). See the
  [Rust API migration notes](docs/proofs-and-native.md#checked-programs-in-the-rust-api).
- Define compatibility, classify limits and add portable conformance cases (BAH-79).
- Document the grammar, name visibility, type equality and expression inference
  rules and add frontend conformance tests (BAH-76).
- Use the Cargo package version in CLI help and generated Rust headers.

## 0.0.1 — initial implementation

- Rust compiler, type inference/checking, exhaustive finite verification, and
  native Rust code generation with no third-party crates.
- Fixed-width wrapping arithmetic, immutable byte buffers, pure/higher-order
  functions, exact finite proof claims, and minimal hosted text output.
- Compile-and-run CLI, freestanding no_std objects with external traps, actionable
  diagnostics, and positive/negative native and verifier tests.
- Experimental Linux/x86_64 freestanding integration; not kernel-ready or a
  general theorem prover. No fully verified compiler claim.
