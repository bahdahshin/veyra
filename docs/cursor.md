# Token provenance and reborrowing (BAH-25)

## Source lemma

For every parser reached from [parse](../src/lib.rs), each completed
`peek` borrows the current initialized token from the live vector, and
`pop` may resume exclusive access to the cursor after cloning it.
Assume the Rust ownership rules and the contracts of safe indexing,
`Vec`, and `String::clone`. Consider normal returns throughout.

1. Successful lexing appends EOF before moving the vector into the parser.
   Thus its length L is positive and the initial index 0 is in range.
   Any growth during lexing precedes the first borrow. Moving the vector
   transfers ownership of its allocation. No parser method replaces,
   resizes, or mutates its elements.
2. Given i < L, indexing the shared vector view derives a reference to
   element i from the allocation's data pointer. Its entire extent lies
   in the initialized prefix. The borrow has the lifetime of the shared
   receiver. An equal numeric address alone would give no such permission.
3. In `pop`, the shared reborrow of the exclusive receiver lasts through
   the clone. The token consists of an owned string and two integers.
   Cloning gives an independent value, so no reference into the vector
   survives in the result. The last use of the reborrow precedes the
   index write. Since i < L <= usize::MAX, i + 1 fits. Updating only
   when i + 1 < L preserves the invariant, including repeated EOF reads.
4. At callers, lookahead comparisons finish before consuming a token.
   In particular, `tail` saves a boolean and a precedence value. The
   branch that still uses `next` to report a chain limit returns before
   `pop`. Diagnostics clone the token in `error`. Thus neither recursion
   nor a returned diagnostic needs a live token borrow across mutation.

## One optimized lowering

At 5c1834e with Rust 1.100.1 on x86_64-unknown-linux-gnu, run
`./dev rustc --offline --release --lib -- --emit=llvm-ir` and inspect
the definition ending in `Parser3pop` in the emitted .ll file under
target/release. Assume a valid exclusive parser argument, disjoint
result storage, and the library contracts above.

The unsigned comparison checks the index at receiver offset 24 against
the length at offset 16. Only the in-range edge needs a token access.
The pointer loaded at offset 8 supplies the base of an inbounds
`getelementptr` with stride 40. For a vector allocation of capacity C,

    0 <= 40*i < 40*(i+1) <= 40*L <= 40*C <= isize::MAX.

Consequently the offset fits and the derived pointer stays in the
original allocation with its provenance. The stride preserves 8-byte
alignment. The string clone reads the first 24 bytes as a String and
the two integer loads (one vector load) cover bytes 24 through 39.
The output writes target separate storage. After these reads the only
cursor write is to the receiver's index, outside the token allocation.
The same bound gives L <= 230584300921369395, explaining the strict
upper bound of 230584300921369396 in the emitted assumption.

## Checked native frame

Run `scripts/check-cursor` with the pinned Rust toolchain, GNU objdump
and local Z3 on x86_64-unknown-linux-gnu. The script builds a clean
release library, compares the object bytes through the normal return
and the clone relocation with [the frame](../proofs/pop.x86_64), and
checks the direct call sites. If code generation changes, review the
translation before updating the bytes. An unmatched frame fails.

The [SMT model](../proofs/pop.smt2) uses mathematical integers with
explicit 64-bit range checks. Z3 must find feasible entries for both
callers and find the disjunction of all violations unsatisfiable.
The variables range over all permitted lengths, indices, placements
and clone write bytes. The proof uses these instruction facts (offsets
in hex, sizes in decimal).

| Site | Translation |
| --- | --- |
| ty + 1ba | Reserve 296 bytes, pass rsp + 96 as destination and r15 as receiver. |
| expr + efa | Reserve 1144 bytes, pass rsp + 128 and r15. |
| pop + 0b..1e | Read length and index, exclude the unsigned bounds failure by the source invariant, save receiver and output, load vector pointer into r13. |
| 22..2e | Compute 5i, scale by 8 and add r13. The pointer operand supplies the allocation identity. |
| 31 | Reborrow the first 24 bytes for String clone. Its destination is the caller's result slot. |
| 37..3d | Read the last 16 bytes using saved r13 and rbp, then store to the output. |
| 43..4b | Increment and store only below length. At EOF the index stays unchanged. |

### Entry and trust boundary

Assume the caller reaches the argument setup with its reserved stack
frame intact, the indicated slot available, and r15 holding the live
exclusive parser from the source lemma. Its receiver and vector are
outside this fresh frame. The solver derives result separation from the
actual slot offsets and frame sizes. It also checks that the clone
argument is the current token with the vector's origin, that both reads
fit, and that no modeled write overlaps the shared token through its
last use. The clone's shared child borrow ends on return. The remaining
read uses the still-live parent. No subsequent access needs the child.

This is a manual instruction translation with a simple allocation-origin
and shared-read model. It trusts objdump, the ABI (including private
stack saves), pointer-preserving lowering of the vector load and offset,
and normal String clone semantics. Clone preserves the source allocation
and callee-saved registers and writes only its output or separate storage.
The check covers neither the full caller control flow nor an independent
derivation of Rust's aliasing semantics from machine bytes.

## Historical verification build

The checkout does not identify the original verification artifact or map
cursor 719 to an instruction. Applying this proof there requires that
mapping, matching instruction and relocation evidence, and a derivation
of the entry contract for that caller. Inlined copies, linking changes
and unwinding remain outside this result.

Run `./dev test --offline --release --lib cursor_reborrows` to exercise
lookahead identity, cursor movement and ownership after parser drop.
