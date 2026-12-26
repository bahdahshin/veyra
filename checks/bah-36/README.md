# Validate name resolution across immutable compiler stages

[BAH-36](https://linear.app/bahdahshin/issue/BAH-36) · Run `checks/bah-36/run` from the repository root.

Use the current immutable definition and expression views. A separate
lowering IR is deferred until a transformation needs its own validation
rule. This prototype adds a source-borrowing phase adapter and a binding
table keyed by source coordinates. It runs alongside the production
frontend without changing the CLI or native emitter.

| Boundary | Required invariant |
| --- | --- |
| Parsed | Owned parser output for one borrowed source. No type annotations |
| Resolved | Each use points to an earlier callable declaration, parameter, local binder or get intrinsic |
| Typed | The compiler accepted the whole slice, every expression has a type except get in callee position, and each result matches the declaration |
| Verified | Fresh Program::load on the original bytes succeeded. The annotation and binding checks still hold and there is one report per proof |

Resolution checks the right-hand side before installing a let binding,
then restores the outer environment on exit. Name links are compared
before and after annotation and after reloading. Stage constructors
are private and transitions consume their input. The final result is
a real Program supplied by the standard verifier. No external report,
unchecked definition slice or cached annotation can enter the adapter.

The tests cover scoped links, phase-specific failures and current
examples. The adapter repeats frontend work and relies on the existing
typechecker and verifier. It checks annotation presence and root result
types, not the full proof of type inference soundness. Integrating these
states into the compiler remains a separate migration.
