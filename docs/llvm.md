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
