# Check temporary freshness and local renaming across generated expressions

[BAH-11](https://linear.app/bahdahshin/issue/BAH-11) · Run `checks/bah-11/run` from the repository root.

Count synthetic v bindings by structural recursion. Leaves, negation,
branch selection and short-circuit operators consume no direct fresh
names. A strict binary expression reserves two. A normal application
reserves the callee and each argument, a buffer its element count and
a let one. The intrinsic get reserves two. Add every emitted child's
demand, including both branch bodies and excluding proofs.

Assuming the starting counter plus demand fits usize and enough storage
exists, induction gives disjoint consecutive intervals. A fresh step
claims the first unused number and increases the counter by one. A child
reserves its own interval before the next allocation in generation order.
Textual order need not match allocation order. Fixed names such as r
are block-local and do not consume v numbers.

The executable check counts exact output identifiers in both modes,
from one to 256 lets. It compares emitted source byte for byte under
length-preserving alpha renaming of variables chosen to collide with
temporary names. The fixture has no string literal containing synthetic
binding text. This is scoped coverage of actual emission. Bounding
counter demand for arbitrary source files and proving all variable
lookups for all ASTs remain open.
