# Verify output serialization through compiled wrappers and proof erasure

[BAH-14](https://linear.app/bahdahshin/issue/BAH-14) · Run `checks/bah-14/run` from the repository root.

Build one empty string and one ordered sequence of all one- and
two-byte UTF-8 scalars, plus six boundary scalars around wider sequences,
surrogates and the maximum character. Use a Rust UTF-16 escape writer
for the Veyra input and the original UTF-8 bytes for the output oracle.
Inspect each emitted byte literal including embedded zero and require
that the separately compiled executable writes exactly those bytes.

Adding an earlier proof with its own buffer and read must preserve the
entire emitted Rust string. Its false mutation must fail loading.
Shifting the source lines is harmless here because the only executable
operation is literal output, with no source-indexed arithmetic traps.
Freestanding emission must reject this entry.

The result is specific to these hosted payloads, successful process I/O,
the platform's Rust toolchain and the chosen proof. It does not prove
general erasure, arbitrary serialization or behavior after I/O failure.
