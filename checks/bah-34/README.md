# Replay checked cursor edges against the ordinary release object

Run `checks/bah-34/run` from the repository root.

This complements scripts/check-cursor with a separate Rust checker for
the pinned GNU/Linux x86-64 target. A fresh release library is compiled
without path remapping. Rust reads the raw-byte and relocation columns
of GNU objdump. It independently calculates the signed relative target
from instruction bytes, without using the printed branch target or
the existing awk control-flow extractor.

For each of pop, ty, expr and expect, check the unsigned index comparison
and both successors of the bounds branch. The taken edge must reach the
specific argument setup and relocation for panic_bounds_check, including
the instruction bytes after the normal pop return. Check the sticky-index
branch skips precisely one store, including in the three inline copies.
At both out-of-line call sites, verify the destination formation, receiver
move and direct call relocation. For expect cleanup, verify the zero
capacity edge reaches the resumption sequence and the other edge issues
the deallocation call. Mutating a branch displacement, receiver move or
panic symbol must change acceptance.

The short sequences below are local execution certificates. Their
starting offsets and expected operands come from review of this target.
A matching trace checks these edges only, conditional on entry at the
named comparison or setup. GNU object extraction, register meanings,
C ABI contracts, callee behavior, unwind routing and unrelated paths
remain trusted or outside scope. The check never executes a panic path.
It is not a complete decoder, symbolic executor or proof of linked code.

## Evidence boundary

[BAH-34](https://linear.app/bahdahshin/issue/BAH-34) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
