# Check every first failure rank in two mixed proof domains

[BAH-9](https://linear.app/bahdahshin/issue/BAH-9) · Run `checks/bah-9/run` from the repository root.

For binders byte then Boolean, rank is 2x + b. For the reverse order
rank is 256b + x. The oracle decodes each rank and synthesizes a formula
false at exactly that tuple. A second instance forces a division trap
at that same tuple. Each includes an earlier successful declaration.
The false instance also contains a later false declaration, so replacing
the first diagnostic with the last would fail the check.

Exercise both loading and standalone verification, including retyping
of parsed declarations, updates to the environment, ordinary calls,
short-circuiting, rendering mixed bindings and report ordering. Combined
with the [tuple proof](../../docs/tuples.md), this tests the concrete
visitor boundary for two signatures. It does not verify every map
operation, establish failure order between several failing tuples of
one predicate, or prove correctness for arbitrary definitions.
