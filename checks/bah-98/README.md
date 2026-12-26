# Build inspected freestanding objects for explicit x86-64 target profiles

Use `checks/bah-98/object examples/freestanding.vy x86_64-unknown-linux-gnu x86-64 build-output` with a fresh output directory. The experimental wrapper verifies the source and compiles Rust emitted by the existing freestanding backend. Choose an installed x86_64-unknown-linux-gnu, x86_64-unknown-none or x86_64-unknown-linux-musl target. No implicit target downloads or host fallback. The tested configuration is Linux GNU. The other target profiles require their own installed core libraries and target execution before declaring support.

The descriptor identifies the target, CPU, toolchain, active CPU features and panic strategy. ABI revision v1 names this experiment only. Exported functions use the target C ABI and the [current contract](../../docs/freestanding.md). Require a nonreturning veyra_trap(u32,u32) if referenced. New helper symbols fail the closed allowlist. Keep a complete symbol listing, relocations and disassembly to review stack alignment, calls and unsupported instructions before linking. These data do not prove a bound on callback stack use.

Generic x86-64 and x86-64-v2 allow the target's baseline vector features, including possible compiler-generated vector copies. Neither profile promises a soft-float kernel. There is no source floating point or SIMD override. Static relocation, no red zone and abort are fixed. Section placement, linker policy and stack boundaries remain the embedder's responsibility.

From the repository root, run `./dev build --offline --locked` then `checks/bah-98/run` with the pinned Rust toolchain on PATH.
