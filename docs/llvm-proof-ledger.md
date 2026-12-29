# LLVM proof ledger

Replay from a clean checkout with ./dev test --offline --locked and
scripts/check-obligations for the existing baseline. Passing the baseline
does not transfer a Rust emission theorem to LLVM. Record new evidence
with commit, target, tool hashes, optimization level and reproducer.

| Obligation | LLVM refinement claim | Current status and remaining work |
| --- | --- | --- |
| O1 | Program::load preserves lexical and parse judgments on the input bytes | Shared assumption, recheck BAH-169 |
| O2 | Every executable node has a sound annotation and binding | Shared assumption, recheck BAH-169 |
| O3 | The evaluator implements ordered semantics including first trap | Open BAH-168 |
| O4 | Only successful complete enumeration authorizes emission | CLI rejection tested by checks/bah-182/run, open BAH-168 |
| O5 | Integer, pointer and aggregate encodings preserve values | Prove layout and valid bit patterns for each target |
| O6 | Each reachable block preserves scope, effects and evaluation order | Prove SSA dominance and lazy branch joins by induction |
| O7 | Guards dominate partial operations, including index addressing | Prove safety at zero, length and maximum values |
| O8 | Direct, indirect and foreign calls preserve signatures and values | Prove SysV classification including register exhaustion |
| O9 | Serialized IR denotes the constructed control flow | Establish round trip beyond LLVM structural verification |
| O10 | Verified bytes and selected tools determine the published artifact | Test alias rejection and failure preservation, prove process model |
| O11 | Linked execution refines source output or located trap | Establish bootstrap, I/O and trap refinement for each target |

O5–O9 remain open under BAH-170 and O10–O11 under BAH-173. These rows
describe LLVM-specific subclaims. Compare against the authoritative
obligation definitions before composition under BAH-178. Trust the Rust
compiler building Veyra, LLVM parser, verifier, optimizer, code generator,
platform linker, libc, ABI, OS and processor until separately justified.
The freestanding caller supplies valid values, stack and a nonreturning trap.
