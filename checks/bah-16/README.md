# Check conditional x86-64 refinement for three emitted arithmetic routines

[BAH-16](https://linear.app/bahdahshin/issue/BAH-16) · Run `checks/bah-16/run` from the repository root.

On the pinned x86-64 GNU/Linux object path, a caller providing unsigned
32-bit arguments in the low halves of RDI and RSI receives the following
results in EAX, modulo 2³². High halves are arbitrary. The checker calls
the actual CLI, requires the exact nonrelocatable instruction bodies at
section offset zero and checks their manually supplied semantics in Z3.

| Symbol suffix | Decoded operations before RET | Source observation |
| --- | --- | --- |
| affine | add ESI to EDI, LEA EDI times five into EAX, add seven | (x+y)×5+7 |
| step | LEA RDI times three into EAX, increment | 3x+1 |
| twice | LEA RDI times nine into EAX, add four | step(step(x)) |

Each LEA computes the low 32 bits of base plus scaled index. Only the
ADD to EDI updates the argument registers. The procedures touch no
callee-saved registers or data memory. RET consumes a valid return
address supplied by the caller. The solver must find a wrapping input,
refute disagreements on all arguments and find a disagreement for each
of two deliberately incorrect transfer functions.

Assume the pinned host, successful compilation of these exact sources,
valid SysV entry, normal instruction execution and return, faithful GNU
objdump decoding, the stated instruction semantics and a correct local
Z3. Linking must preserve these bytes and symbol entry points. The result
does not generalize to other compiler versions, traps or the full backend.
A changed instruction sequence requires a new semantic review.
