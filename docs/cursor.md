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

## Reproducible caller baseline

Run `scripts/check-cursor` from a clean checkout on x86_64-unknown-linux-gnu
with Rust 1.100.1, GNU binutils, awk and local Z3 (tested with binutils
2.44 and Z3 4.13.3). The pinned test job runs the same command. It builds
the locked release library offline twice in separate target directories,
remaps the checkout path and requires identical archives. Across runs
the stable comparison is the checked instruction evidence below.

* [pop](../proofs/pop.x86_64) records the normal path through return,
  including branch displacements and the clone relocation.
* [callers](../proofs/callers.x86_64) records offsets, bytes and relocations
  for the predecessors of each direct call and the full expect helper.
  [The extractor](../proofs/callers.awk) follows branches backwards from
  each call, including fallthrough and both conditional edges. For the
  one indirect jump per caller it includes every dispatch table entry.
  A PC-relative entry at byte offset k resolves relative to the table
  base at the relocation addend minus k. The targets follow the jump
  bytes in the evidence. Other calls are summarized on normal return.

A changed record fails the check. Review the disassembly, control flow
and model together before accepting a new baseline. The recorded bytes
are evidence for the manual translation, not a verified x86 decoder.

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

### From method entry to the two pop calls

Start at entry to ty or expr with the live exclusive parser from the
source lemma in rsi, initial index j, length L, an ABI-aligned stack,
and sufficient fresh stack space disjoint from the parser and vector.
Under the normal call contracts below, **whenever control reaches the
direct call**, the following conditions hold.

1. **Receiver.** The moves at ty+14 and expr+16 preserve the incoming
   pointer in r15. No instruction on either predecessor path overwrites
   r15 after that move. The expect helper saves it at +01 and restores
   it at +18d on success. The final moves at +1b7 and +ef7 pass this
   same pointer, including its origin, back in rsi.
2. **Index.** Both paths read and clone a token inline (ty+b2..fa,
   expr+1c..20 and +ba..f3). Dispatch to the buffer type arm at ty+12b
   leads through expect at +146 and +185. Dispatch to the print test at
   expr+58a leads through expect at +751. Each successful expect performs
   one more cursor step at expect+20..76, then returns the owned token
   at +15d..190. Each step writes only the index, and only if incrementing
   leaves it below L. Thus the call index is min(j+3,L-1) in ty and
   min(j+2,L-1) in expr. The solver checks each intermediate token extent
   and the final index for all entry indices, including sticky EOF.
   Ignoring the text and depth predicates enlarges the proof domain.
3. **Destination.** Six pushes and the subtraction at +0a give the
   aligned local stack base. The following byte intervals relative to
   that base are pairwise disjoint in each row. The first 88 bytes cover
   both the depth diagnostic and expect scratch space. The solver checks
   bounds, alignment, and separation from the receiver and token storage.
   No earlier operation on these paths uses the destination.

| Caller | Scratch | Saved locals | First token | Destination |
| --- | --- | --- | --- | --- |
| ty | [0,88) | [176,184) | [256,296) | [96,136) |
| expr | [0,88) | [256,272) | [368,408) | [128,168) |

Z3 checks these conclusions together with the pop obligations. The
script also requires counterexamples when the receiver loses its origin,
the result overlaps scratch, a cursor step is skipped, or a save is lost.

### Trust boundary

The proof assumes valid Rust method entry, the observed layout and
calling convention, ordinary balanced returns, and the correct lowering
of pointer loads, offsets and reborrows. It uses the normal contracts of
String clone, comparison, diagnostics and deallocation. In particular,
clone preserves the input and writes only fresh storage and its result,
diagnostics leave the parser unchanged, and dropping a cloned string
does not free the original. Shared token reads end before the exclusive
index update. The proof trusts the disassembly and manual translation.
It covers the two direct calls in this object. It does not prove arbitrary
upstream machine code establishes valid Rust method entry, general Rust
aliasing semantics, other inlined calls, linking or unwinding.

## Historical verification build

The checkout does not identify the original verification artifact or map
cursor 719 to an instruction. Applying this proof there requires that
mapping, matching instruction and relocation evidence, and a derivation
of the entry contract for that caller. Inlined copies, linking changes
and unwinding remain outside this result.

Run `./dev test --offline --release --lib cursor_reborrows` to exercise
lookahead identity, cursor movement and ownership after parser drop.
