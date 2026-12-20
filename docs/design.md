# Veyra 0.0.1 implementation decisions

The Rust-like systems, Lean-like reasoning, and Haskell-like functional goals
remain fixed in one language. Native compilation and deterministic compiler
checks, rather than an LLM's judgment, are part of that direction. Kernel use is
a long-term goal; this release demonstrates a narrow freestanding library path.

## Toolchain and version

Veyra remains 0.0.1, the initial version requested by the user. Cargo.toml,
Cargo.lock, the CLI and documentation use that version. This repository had no
other release/versioning convention. The compiler is now Rust (standard library
only, no dependency crates). It emits Rust and invokes the pinned rustc. Generated
programs are native machine code; they do not invoke Veyra or an interpreter.
The former Python compiler/tests were replaced by Rust and are not dependencies.
There is no C/C++ implementation or C code generation. Rust's ordinary native
linker may use a system linker driver for hosted builds.

Official rustup installed a minimal Rust toolchain and rustfmt under
`/workspace/.veyra-tools`, with `--no-modify-path` and workspace-local RUSTUP_HOME
and CARGO_HOME. The `dev` and `veyra` launchers change only child-process settings.
Future invocations disable automatic rustup installation. Building/testing is
fully offline after toolchain installation. A missing rustc is reported; the
compiler never downloads tools or libraries.

## Chosen subset

| Area | Implemented decision | Limits |
| --- | --- | --- |
| Systems semantics | u8/u32 unsigned wrapping operations and fixed inline byte buffers; checked indexing and division. | No general memory model, pointers, mutation, ownership/borrowing, allocator, volatile I/O, atomics, or language-level unsafe boundary. |
| Memory safety | Immutable by-value buffers and checked reads; no exposed references or manual deallocation. | Safety comes from restricting the language, not a Rust-like borrow checker. Native indexing uses a guarded unsafe backend operation; its correctness is trusted and tested. |
| Functional composition | Pure functions, function values, higher-order arguments/returns, immutable bindings and strict evaluation. | No closures, currying, polymorphism, algebraic data types, pattern matching, monads, type classes, or laziness. No specific Haskell feature is implied by the goal. |
| Proof integration | Enumerate full small finite domains and evaluate typed program definitions. | No independent proof kernel, proof terms, dependent types, induction, or general theorem proving. |
| Effects | Only a non-callable output-main can print one literal in hosted mode. Proofs and ordinary functions stay pure. | No general effect system, reusable I/O functions, computed strings, or freestanding printing. |
| Native backend | Emit typed Rust with explicit evaluation order, wrapping operators, C-ABI functions, repr(C) buffers. | The compiler/backend/rustc/LLVM/linker are not formally verified. Internal ABI/export naming may change. |
| Freestanding | no_std object output, static relocation, no red zone, external trap, no hosted entry. | Tested on Linux/x86_64; not a bootable kernel or a kernel target configuration. Memory/compiler helpers can remain on other paths/targets. |
| Cost | No explicit heap allocation in generated pure function bodies; fixed payloads and function pointers. | By-value copies, runtime checks, stack use, possible helper calls and optimization are not certified. Hosted output uses Rust std; compiler/reference evaluator use hosted allocation. |

## Requirements coverage

P1-P3 are partly realized by fixed arithmetic, buffers and runtime checks, not by
general systems memory access, ownership, or a certified cost model. P4-P7 are
realized for exact finite propositions and pure source semantics; they do not
establish arbitrary program correctness, mutation invariants, or compiler
soundness. P8 has offline builds, a pinned host toolchain, examples and Rust tests;
bit-for-bit reproducibility and cross-target support are unproven. P9 is exercised
by higher-order buffer computations and finite claims in one source language.
The original `specs` remains a requirements draft; new stated constraints are
recorded separately there and do not turn incomplete goals into implemented facts.

## Verification and trust

All CLI paths parse and typecheck the entire source, then recheck all proofs before
code emission or runtime output. No proof cache, admission, arbitrary axiom,
external solver, or LLM participates. Each quantified domain is complete. A false
case reports bindings; a trap, case limit, step limit, or nesting limit is a hard
failure. No partial/unknown result is labeled verified.

The Rust verifier evaluates the same typed source definitions used for codegen.
Generated proofs are erased; the runtime still checks bounds and zero divisors.
The trusted base includes the lexer, parser, typechecker, exhaustive enumeration,
evaluator, code generator, Rust toolchain, linker, platform and hardware. Finite
verification is a computation within that trusted base, not an independent
certificate or a theorem about the native compiler. Source-level truth is carried
to the executable only under the backend/compiler correctness assumption.

## Validation scope

Tests port the prototype's positive/negative semantic cases to Rust, compare
native results with a Rust reference evaluator across operators and function/
buffer values, reject false/oversized/trapping proofs before artifact creation,
exercise purity, check exact text bytes/escapes, and test diagnostics and artifact
preservation. Freestanding tests statically link a no_std/no_main harness without
libc, run computations and trap paths, and inspect ELF headers for absence of a
dynamic loader. The required toolchain must already be present for these tests.
These checks are evidence for the tested subset and host, not proof of general
soundness, kernel readiness, constant time, resource bounds or target portability.
