# Exercise the linked bcmp target on Parser::expect literals

Run `checks/bah-31/run` from the repository root.

The pinned fixture shows a relocation to bcmp followed by test eax,eax
and a jump on zero. For equal-length inputs, call the native symbol in
a separately linked Rust probe through an opaque function pointer. The
oracle uses ordinary byte loads and a manual byte loop. An undefined
dynamic bcmp reference in that executable is required so compiler
constant folding alone cannot pass the test.

The driver takes the literal set directly from Parser methods and checks
that every self.expect occurrence is covered by the extraction. For
one- and two-byte literals it tests every possible input of the same
length, including non-UTF-8 data. For the four-byte keyword it enumerates
all substitutions at every pair of positions. It varies operand offsets,
surrounding bytes and tests exact self-aliasing. The negative control
ignores the last byte, and must produce a disagreement for each literal.

This establishes a finite differential result for the dynamically linked
implementation selected on the test host. Longer inputs with more than
two differing bytes, all addresses, implementation-specific overreads,
other dispatch variants and historic symbol resolution remain open.
The test assumes valid Rust-to-libc ABI linkage and the memory safety of
the comparison itself.

## Evidence boundary

[BAH-31](https://linear.app/bahdahshin/issue/BAH-31) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
