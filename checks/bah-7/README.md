# Check annotation soundness over a finite type and operator matrix

[BAH-7](https://linear.app/bahdahshin/issue/BAH-7) · Run `checks/bah-7/run` from the repository root.

The domain contains bool, both integer widths, buffer lengths 1 and 2,
and a unary byte predicate. For each ordered input and declared result
triple, test all 13 operators, a conditional and a unary call. This gives
6³ × 15 = 3,240 typed judgments. The oracle admits exactly 26 binary
judgments, six branch judgments and 36 applications. It inspects the
inferred types at each successful node in the returned Rust AST.

No runtime input is needed to decide these signatures. In particular
the two unequal buffer sizes distinguish width-sensitive equality from
a broad buffer class. An exact match is required for function arguments.
This checks the real annotation pass against a bounded set of derivations.
It does not establish soundness for arbitrary types, scopes or programs.
