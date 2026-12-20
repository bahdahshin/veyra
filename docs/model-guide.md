# Writing Veyra with a model or editor

Treat this reference and `docs/language.md` as the source of truth. Veyra is a new,
small language; do not guess Rust, Lean or Haskell syntax and expect it to work.
A model supplies a draft; the compiler performs deterministic checks. Passing
checks does not establish unspecified properties or overall correctness.

## Working patterns

```text
fn inc(x: u8) -> u8 { x + 1u8 }
fn twice(f: fn(u8)->u8, x: u8) -> u8 { f(f(x)) }
proof inc_inverse(x: u8) { inc(x) - 1u8 == x }
fn main() -> u32 {
    let bytes = [1u8, 2u8];
    let result = twice(inc, get(bytes, 1u32));
    if result == 4u8 { 4u32 } else { 0u32 }
}
```

Use `fn name(parameters) -> Type { let ...; final_value }`; there is no `return`.
Types: `u8`, `u32`, `bool`, `[u8; N]` (N=1..256), `fn(T,...)->R`. Definitions
can refer only to earlier pure functions. Function values cannot capture local
variables; there are no closures or recursion. Bindings cannot shadow names.
Unsuffixed integers are u32; use `1u8` when matching byte values. Do not insert
casts, loops, mutable bindings, references, Rust macros, Lean tactics or type
classes: none are supported. Buffers are immutable values. `get(bytes,index)`
requires a u32 index and keeps its runtime bounds check.

Write `proof name(x: u8, flag: bool) { boolean_expression }` for complete finite
claims, not examples masquerading as universal proofs. At most 65,536 tuples are
accepted, with 1,000,000 evaluator steps per tuple. A runtime trap in any tuple
fails the proof. Use guarded expressions for partial arithmetic; e.g.
`x == 0u8 || (x / x == 1u8)`. Arithmetic wraps, including inside proofs.

## Iterate using feedback

1. Read the language reference and relevant example before drafting syntax.
2. Run `./veyra check file.vy`; read the first filename/line/column and source caret.
3. For a type mismatch, match explicit widths; no implicit numeric conversion
   exists. For an unknown name, check spelling, declaration order and purity.
4. For a false proof, use the reported counterexample to inspect the actual
   function and specification. Correct the intended behavior/claim; do not delete
   an obligation merely to make the build succeed or replace a full domain with samples.
5. For a trap, guard the divisor or prove the chosen index stays in range. For a
   budget/domain limit, simplify or split independent claims; the result is unknown,
   not verified. Proof automation and induction are not available.
6. Build and run native code; retain regression tests for behavior and rejection
   cases. Use `object` for pure freestanding libraries and supply their trap/startup.

`check` explicitly distinguishes typechecked functions from finite verified
propositions. All emission paths recheck proofs; failed verification emits no new
artifact. An older output can remain after a failed build, so check the command's
exit status before executing it. The compiler cannot check unstated intentions,
general kernel safety, timing/resource bounds, or its own correctness.
