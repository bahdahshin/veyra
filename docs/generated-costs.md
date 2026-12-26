# Inspecting native buffer and callback costs

Run `benchmarks/cost/inspect` from a clean checkout on x86-64 GNU/Linux
with the pinned Rust toolchain and GNU binutils. It checks the [fixture](../benchmarks/cost/probe.vy),
prints the generated freestanding Rust and disassembly with relocation
targets, and compares exports and unresolved symbols with the expected
lists. Keep the full output when comparing compiler revisions. Inspect
the instruction shapes below again even when those lists match.

## Observations

Measured on the compiler at 11d98a8 using Rust 1.100.1, LLVM 23.1.5 and
binutils 2.44, with the ordinary object command (optimization level 2,
panic abort, red zone disabled). Text size is per exported symbol in
bytes. Stack change counts pushes and explicit reservations below the
entry stack pointer, excluding incoming arguments, return addresses and
the internals of callees.

| Export | Text | Local stack change | Behavior |
| --- | ---: | ---: | --- |
| increment | 4 | 0 | One add via LEA and return |
| known | 4 | 0 | Same entry address as increment, no dispatch |
| via_pointer | 7 | 0 | Two register moves and an indirect tail jump |
| byte_at | 37 | 8 | One bounds check, one indexed load on success, trap call on failure |
| copy_block | 25 | 8 | Copy 256 bytes from the incoming argument to caller-provided result storage through memcpy |
| send_twice | 69 | 280 | Three saved registers plus one reused 256-byte outgoing argument area |

The two callback calls in send_twice each require a full argument copy
in this object. At offsets 0x21 and 0x32, REP MOVSB moves 256 bytes each
time. The first result survives the second call in a register. This means
512 bytes copied over the calls but only 256 bytes of outgoing space
reserved at once. The source-level local binding does not itself require
a stack slot. Similarly the temporary for byte_at aliases the incoming
storage after optimization. The caller may still pay for passing that
buffer by value.

An unknown callee requires dispatch and can itself allocate or consume
arbitrary stack. No allocation API appears in the generated source or
the object's external references. In this fixture the embedder must
supply memcpy and a non-returning veyra_trap as described in the
[freestanding guide](freestanding.md). The compiler process allocates
during verification. These measurements concern the emitted object only.
They do not bound the complete call chain, predict processor cycles, or
guarantee the same optimization on another build.
