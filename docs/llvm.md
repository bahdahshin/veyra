# Native LLVM backend (experimental)

[BAH-181](https://linear.app/bahdahshin/issue/BAH-181)
tracks the [project specification](https://linear.app/bahdahshin/document/veyra-llvm-backend-direct-native-compilation-specification-1cb94954b8b1).

The compilation boundary is a single immutable Program returned by Program::load.
Validate the selected target, erase proof-only code, serialize LLVM IR, assemble
and verify, optimize and verify again, then emit ELF. Hosted builds link an
object with system startup and libc. Freestanding builds stop at the object.
No backend may be selected implicitly after an LLVM failure.

## Integration gates

| Gate | Required evidence | Owner issue |
| --- | --- | --- |
| Frontend | False proofs and aliases rejected before tool invocation | BAH-182 |
| IR | Verified control flow, evaluation order and boundary cases | BAH-183, BAH-186 |
| Object | Tool manifest and failure injection | BAH-185 |
| ABI | Caller and callback probes with aggregates | BAH-187 |
| Execution | Hosted byte comparisons and QEMU serial records | BAH-188, BAH-189 |
| Independence | Offline process trace and runtime dependencies | BAH-190 |
| Correctness | Scoped ledger, source locations and differential corpus | BAH-184, BAH-191 |
| Promotion | Repeated measurements, reviewed gaps and rollback | BAH-192, BAH-193 |

Treat each gate as pending until the exact compiler revision has evidence.
Compile the compiler itself with Rust as before. No release or change to
the default backend is implied by this integration plan.

## Installation and first build

On Debian 13 x86-64 install llvm-19 (19.1.7), gcc, libc6-dev and binutils.
Use a prebuilt veyra or build it once with ./dev build --offline --locked.
Use the binary directly to avoid rebuilding the compiler from the launcher.
The driver resolves llvm-as-19, opt-19 and llc-19 on PATH. For a custom
installation set VEYRA_LLVM_BIN to a directory containing the unsuffixed
executables. Keep cc and nm on PATH. No automatic downloads occur.

```sh
v=target/debug/veyra
"$v" emit-llvm examples/buffer.vy -o /tmp/buffer.ll
"$v" build examples/buffer.vy --backend llvm -O2 -o /tmp/buffer
/tmp/buffer
"$v" run examples/greeting.vy --backend llvm
"$v" object examples/freestanding.vy --backend llvm -O0 -o /tmp/embed.o
nm -u /tmp/embed.o
```

Expect 31, then Hello, Veyra! and the external veyra_trap symbol.
Build and run target Linux x86-64 with glibc. Object emits an ELF64
relocatable for x86_64-unknown-none. Supply a valid SysV caller and trap
hook as in [freestanding](freestanding.md). Check native optimizer and
stack requirements on the actual target. The default LLVM level is -O0.
Use emit-llvm with --freestanding for library IR. emit-rust stays separate.

A version error means one of the LLVM tools is absent or mismatched.
An unexpected import means a freestanding dependency was rejected.
Inspect the output of emit-llvm and rerun the relevant tool on that IR.
If the host linker fails, check cc, startup files and libc development
headers. An LLVM failure never initiates a Rust build.

## Decision — hold the default switch

Rust remains the default. To revert an invocation use --backend rust,
remove LLVM optimization flags and supply the usual Rust toolchain.
Keep both implementations through a review cycle.

Local evidence includes [isolation](../checks/bah-190/run),
[ABI probes](../checks/bah-187/run), [QEMU traces](../checks/bah-189/run),
[parity checks](../checks/bah-191/run) and [measurements](../checks/bah-192/README.md).
The pilot found slower compilation. Require green hosted CI, reviewed
[proof gaps](llvm-proof-ledger.md), debug-location support, ABI coverage,
toolchain provenance and dependency notice review before reconsidering.
No registry publication or change in distribution status is authorized.
