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

## Remaining native obligation

The checkout does not identify the verification artifact or map cursor
719 to an instruction. To apply this lemma there, identify the frame and
trace its incoming pointer back to the live vector, establish the caller
and result separation above, and check all intervening accesses through
the last use. The observed offsets are build-specific. This argument
does not certify machine code, other frames, or unwinding.

Run `./dev test --offline --release --lib cursor_reborrows` to exercise
lookahead identity, cursor movement and ownership after parser drop.
These observations cannot establish pointer provenance on their own.
