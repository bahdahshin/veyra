# Veyra 0.0.2

[Versioned tutorials and reference](docs/guide.md) · [Contributing and review](CONTRIBUTING.md)

Veyra is an early-stage compiled language exploring Rust-like low-level control,
Lean-like checked reasoning, and Haskell-like functional composition in **one
language**. Correctness checks run in the compiler; they do not depend on an LLM.

The compiler, typechecker, exhaustive finite verifier, and reference evaluator
are implemented in Rust with no third-party crates. Code generation uses Rust
and `rustc` to produce native executables or freestanding objects. No Python,
C source, or C++ is part of the toolchain. Rust may use a system linker driver.

The implemented subset has `u8`, `u32`, `bool`, fixed-size immutable byte buffers,
pure functions, function values, higher-order parameters, `let`, conditionals,
and compile-time proof declarations. It is **not kernel-ready**, a Rust/Lean/
Haskell replacement, or a fully verified compiler.

## Build and use

For end users, see [Installation and supported hosts](docs/installation.md).
For development, use the toolchain in `rust-toolchain.toml` and its host linker.
There are no Cargo dependencies to fetch. In this workspace, Rust was installed
with official rustup under `/workspace/.veyra-tools`; shell profiles and permanent
system settings were not changed. `dev` and `veyra` activate those tools only for
their own processes, or use tools already on PATH elsewhere. They never install
missing tools automatically.

From the repository root:

```sh
./dev build --offline
./veyra --version
./veyra check examples/buffer.vy
./veyra run examples/buffer.vy
mkdir -p build
./veyra build examples/buffer.vy -o build/buffer
./build/buffer
./veyra emit-rust examples/buffer.vy -o build/buffer.rs
./dev test --offline
```

`run` compiles and runs a native executable. `build` saves one for independent
execution. Both produce `31` followed by a newline for the buffer example.
`eval` is an optional Rust reference evaluator for differential testing; normal
program execution does not interpret the source. It retains the prototype's
per-execution budget; native executables do not use that budget.

The checkout launcher runs Cargo offline with the lockfile and defaults to debug.
Use `VEYRA_PROFILE=release ./veyra --version` for an optimized build. Both
profiles check freshness before running and stop on build failure. Direct
binaries skip this check and need `rustc` on PATH or `VEYRA_RUSTC` for native
compilation. See [release builds and compatibility](docs/releases.md).
Create output directories first. Builds publish artifacts only after success;
on failure, a pre-existing output remains unchanged. Always check the exit code.

## Continuous integration

The [Tests workflow](.github/workflows/tests.yml) runs on pull requests,
merge queue entries, pushes to `main`, and `v*` tags. To run it manually,
select **Actions → Tests → Run workflow**.

| Check | Local equivalent on x86-64 GNU/Linux |
| --- | --- |
| `obligations` | `scripts/check-obligations` rebuilds offline and runs each executable `checks/bah-*/run` in a separate process, including certificate replay and negative controls. Requires the pinned Rust tools, Z3 and GNU binutils. |
| `inputs` | [Review tracked inputs and rebuild pinned snapshots](docs/inputs.md) with `scripts/check-inputs` and `scripts/source-snapshot` |
| `baseline` | [Replay the frozen compiler and proof inputs](docs/inputs.md#verification-baseline) via `scripts/check-baseline` with Z3 and GNU binutils |
| `test (pinned)` | `./dev build --offline --locked` and `./dev test --offline --locked --no-fail-fast`, plus [proposal model tests](CONTRIBUTING.md#design-proposals) |
| `test (minimum)` | Same commands with the [minimum Rust toolchain](docs/installation.md) |
| `cursor` | `scripts/check-cursor` with GNU binutils and Z3 |
| `tuples` | [Assignment enumeration proof](docs/tuples.md) via `scripts/check-tuples` with Z3 |
| `arithmetic` | [Evaluator arithmetic proof](docs/o3.md) via `scripts/check-arithmetic` with Z3 |
| `indexing` | [Generated buffer indexing proof](docs/o7.md) via `scripts/check-indexing` with Z3 |
| `representation` | [Buffer layout and byte preservation](docs/o5.md) via `scripts/check-representation` with Z3 |
| `candidate` | `scripts/check-launcher` and `scripts/release` in a [clean checkout](docs/releases.md) |

Cargo discovers unit, integration and documentation tests automatically.
The candidate job runs the suite in release mode and compares two builds.

## A program with compile-time verification

```text
fn increment(x: u8) -> u8 { x + 1u8 }
fn apply(f: fn(u8)->u8, x: u8) -> u8 { f(x) }
proof increment_wraps(x: u8) { increment(x) - 1u8 == x }

fn main() -> u32 {
    let bytes = [10u8, 20u8, 30u8, 40u8];
    let value = apply(increment, get(bytes, 2u32));
    if value == 31u8 { 31u32 } else { 0u32 }
}
```

Arithmetic wraps at its declared unsigned width. The proof checks **all 256 byte
inputs** using the actual function definition. False claims report counterexample
inputs and prevent code emission. All declarations are typechecked, including
unreachable branches. Every proof must succeed before `build`, `object`,
`emit-rust`, `run`, or `eval`. There is no stale proof cache or unchecked admission.

Only the exact declared propositions are verified. Other functions are reported
as typechecked, not automatically proven correct. Proof binders support complete
`bool` and `u8` domains, at most 65,536 tuples. This is exhaustive finite
verification, not induction, dependent types, arbitrary theorem proving, or a
proof of compiler correctness. Traps and resource exhaustion fail verification.
The [arithmetic example](examples/arithmetic.vy) checks all 65,536 byte pairs.

## Systems and freestanding code

```sh
./veyra check examples/freestanding.vy
./veyra object examples/freestanding.vy -o build/library.o
./veyra emit-rust examples/freestanding.vy --freestanding -o build/library.rs
```

Objects use `no_std`, fixed inline buffers, wrapping arithmetic, and an external
non-returning `veyra_trap(line, column)` handler. They have no hosted entry wrapper,
printing, allocator API, or mandatory Rust `std` runtime. The embedding system
supplies startup and trap handling. Tests link and execute a static, freestanding
Linux/x86_64 harness with no libc or dynamic loader, including bounds/division
trap cases. This is not a bootable kernel test.

General kernel work still needs pointers, mutation, ownership, volatile/atomic
operations, device I/O, interrupts, target/ABI control, and many more guarantees.
Large buffers or other targets may require memory/compiler helper routines.
See [freestanding integration and limits](docs/freestanding.md).

## Diagnostics and reference

Frontend errors include a filename, line/column, a source caret and a repair hint.
The [model guide](docs/model-guide.md) provides a short grammar, working patterns,
and a compile/check/fix workflow; no language training data is required to read
it. This does not guarantee an LLM will generate correct code. The compiler checks
supported invariants and declared finite propositions regardless of who wrote it.

See the [language reference](docs/language.md), [grammar, names and types](docs/grammar.md),
[execution, memory and effects](docs/execution.md),
[finite proof logic, certification and replay](docs/finite-logic.md),
[proof foundations and native representation](docs/proofs-and-native.md),
[language evolution, limits and conformance](docs/conformance.md),
[design and requirements coverage](docs/design.md),
and [the requirements draft](specs). Syntax may evolve.

The existing output-only `main() -> unit { print("literal") }` remains supported
for hosted smoke tests, with exact UTF-8 output and no added newline. It cannot
be called, used in proofs, or compiled into freestanding objects. The external
playground file is left unchanged.

## License

Veyra is licensed under the [Apache License, Version 2.0](LICENSE)
(SPDX `Apache-2.0`). Third-party materials retain their own terms and notices.

Using Veyra to compile your code does not by itself change its license.
If you redistribute code that includes parts of Veyra or third-party
components, review the license and notice requirements for those parts.
