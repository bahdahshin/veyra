# Composition and generated function values

Run `./veyra check library/composition/pipeline.vy` for the finite
claim. On Linux x86-64 run
`./dev test --offline --test compiler generated_composition`
for the generated representation checks.

## Pointwise rule

For two total pure functions f and g, characterize their behavior with
relations F(x,y) and G(x,y). Assume that g maps admissible input x to
a value y satisfying G(x,y), and that every such y is admissible for f.
If f returns z satisfying F(y,z), strict evaluation of f(g(x)) returns
z satisfying the composed relation for that intermediate y. Applying the
rule twice gives the same chain of witnesses for either grouping of
three functions. This reasoning requires all called functions to be
defined on their actual inputs. Reordering calls or skipping a trap
is not justified. Resource exhaustion cannot prove a claim.

Here the functions are total byte successor and doubling, both modulo
256. The selectors encode all triples drawn from these two functions.
The proof checks both groupings against a direct model over all eight
triples and 256 bytes, including overflow. Reversing the inner and outer
functions invalidates the proposition. This finite family does not
quantify over arbitrary functions.

## Representation rule and evidence

Relate source bytes and Booleans to the same native scalar values. Relate
a function value to a C-ABI function pointer when it accepts related
arguments and returns related results on every admissible input, without
side effects, unwinding or traps. Apply the same rule recursively when
a function itself is a parameter or result. Under these assumptions,
the intermediate result in the pointwise rule is related on both sides,
so it satisfies the next call's input relation. No code address equality
is required.

The [integration test](../../tests/compiler/representation.rs) uses the
actual emitted functions in separately compiled hosted and freestanding
libraries. A Rust caller assigns each to an explicit function pointer
type and checks returned functions, function arguments and a selector
that itself returns a function. It exercises generated and external
callbacks against an independently written byte oracle across the entire
finite domain. It also checks erasure of the proof name. The tests trust
the frontend, Rust toolchain and host ABI. They do not establish the
general lowering theorem or foreign callback validity.
