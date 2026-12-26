# When an optimization is allowed

[BAH-39](https://linear.app/bahdahshin/issue/BAH-39) sets the acceptance
rule for a future Veyra optimization pass. Veyra 0.0.2 emits Rust from
a checked source program. No Veyra optimizer runs in this revision.
The external Rust optimizer remains part of the trusted toolchain.

## Contract for one pass

Fix the checked source, target, ABI, entry mode, emitted symbols and
[execution assumptions](../execution.md). For every admissible input,
a pass must preserve the full observation below, including for ordinary
functions that have no user proof. Recheck the output representation for
binding, types, effect constraints, control flow and initialized storage.

| Before | Required after |
| --- | --- |
| Pure return | Same typed value. Buffers agree in length and every byte. Function values must agree under every admissible future call |
| Hosted output | Same ordered byte writes, including embedded zeros, with the same success and failure behavior |
| Trap | Same first trap, kind, original source coordinates and preceding effects. Keep source identity internally even if the target exposes fewer details |
| Termination | Preserve return, trap or divergence under the same external contracts. Never introduce undefined behavior or a new unsafe precondition |

These observations are stronger than equality on successful runs. For
example, replacing a multiplication by zero with a constant loses a
possible trap in its other operand. Speculating both branches can
introduce a trap absent from the source. Integer addition can wrap at
every node. A monotonicity rule over mathematical integers fails at the
largest byte. Moving a load also needs alias and lifetime evidence.

Keep the original typed tree for checking, diagnostics and certificates.
An optimization may change expression visit counts, so optimized trees
must never determine proof budgets or certificate replay. Always verify
the original source. New target resource requirements need a separate
budget review. This contract does not imply constant time or equal
machine stack size.

## Checking a rewrite

1. Work on a separate immutable emission representation after verification.
   Retain original spans and a map to the checked declarations.
2. An untrusted pass proposes an ordered list of replacements with location,
   rule ID, operands and required side conditions. Bind it to the exact
   input revision and target. Never accept a precomputed success flag.
3. A small checker walks from the original tree, matches each old node,
   independently checks its types, rule and side conditions and reconstructs
   the replacement. Compare the resulting tree with the proposed output,
   including untouched nodes. Run output validation again.
4. Reject stale input, unknown rules, unchecked evidence, uncertain aliasing
   or exhausted checking resources. Discard the proposal and use the
   unchanged verified path. A failed source proof still stops compilation.
   In required-optimization test mode, fail explicitly on fallback.
5. Before enabling a rule, add passing and mutated witnesses, differential
   source/native tests in both modes, and a record of the checked assumptions.
   Finite replay covers exactly the tested domain. Wider types need a
   general rule proof or complete coverage.

## A candidate rule and its negative control

For same-width unsigned operands, replace `e + 0` with `e` when the
right operand is a literal zero. The left operand still executes once at
its original sites. On a return, zero is the additive identity modulo
the operand width. On a trap, adding the literal was unreachable.
In contrast, `e * 0` cannot be discarded without evidence that evaluating
e is total and silent.

The Rust model below checks all byte returns and two distinguishable
trap sites. Each trap variant stands for an arbitrary preserved source
site. It also rejects a changed literal, a changed output and a tempting
but unsound transformation. Run it with
`rustdoc --test --edition 2021 docs/proposals/optimization.md`.

```rust
#[derive(Clone, Copy, PartialEq, Debug)]
enum Expr { Input, Add(u8), Multiply(u8), Constant(u8) }
fn eval(e: Expr, input: Result<u8, u32>) -> Result<u8, u32> {
    match e {
        Expr::Input => input,
        Expr::Add(n) => input.map(|v| v.wrapping_add(n)),
        Expr::Multiply(n) => input.map(|v| v.wrapping_mul(n)),
        Expr::Constant(n) => Ok(n),
    }
}
fn accepts(before: Expr, after: Expr) -> bool {
    // The candidate checker has a closed rule set.
    matches!((before, after), (Expr::Add(0), Expr::Input))
}
let domain = (0..=255u8).map(Ok).chain([Err(17), Err(42)]);
for x in domain {
    assert_eq!(eval(Expr::Add(0), x), eval(Expr::Input, x));
}
assert!(accepts(Expr::Add(0), Expr::Input));
assert!(!accepts(Expr::Add(1), Expr::Input));
assert!(!accepts(Expr::Add(0), Expr::Constant(0)));
assert!(!accepts(Expr::Multiply(0), Expr::Constant(0)));
assert_ne!(eval(Expr::Multiply(0), Err(17)), eval(Expr::Constant(0), Err(17)));
```
