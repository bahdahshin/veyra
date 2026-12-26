# Check Parser::expect byte-view lengths and alias permissions

Run `checks/bah-30/run` from the repository root.

The checked expect fixture saves the expected string pointer at stack
offset 48 and its length in r14. The successful clone returns an owned
String at stack offset 8, whose pointer and length fields occupy offsets
16 and 24. The compare at +7a branches away on unequal lengths. Only then
does the call at +8e receive the cloned payload, expected bytes and
expected length. The driver verifies this byte sequence in the checked
fixture. Run scripts/check-cursor to bind the fixture to the current object.

The SMT query considers any byte read under that call contract. It
checks extent, 64-bit range and disjointness from the cursor update.
The two shared source buffers may overlap if their allocation identity
agrees. The cloned heap allocation is fresh with respect to both sources.
The frame's pointer and length slots must survive the cursor store.
The first two queries witness shared and disjoint sources. A third checks
the absence of an invalid access. The controls remove the length guard and
check that a read at the old end is invalid, and force a conflicting write
through the same address range.

Assume initialized owner and string bytes, a live immutable expected
slice through return, a valid frame and exclusive parser, successful
deep clone and ordinary calling conventions. The model does not establish
these contracts from the callers or prove that a particular libc respects
its read-only footprint.

## Evidence boundary

[BAH-30](https://linear.app/bahdahshin/issue/BAH-30) remains open at historical scope.
The [cursor baseline](../../docs/cursor.md) records the missing mapping.
This check cannot identify an instruction in the unavailable verification
build or establish a claim about other builds.
