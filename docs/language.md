# Veyra 0.0.2 language reference

See the [searchable cookbook and library index](library.md) for runnable examples.

See [Grammar, names and types](grammar.md) for the complete lexical and
syntactic grammars, scope rules, type equality and inference rules for this
version. [Execution, memory and effects](execution.md) defines evaluation
order, termination, resource limits and observable outcomes.
See [evolution and conformance](conformance.md) for compatibility rules and
the distinction between language limits and implementation safeguards.

Veyra source is UTF-8 text. Identifiers use ASCII letters, digits and
underscores and cannot start with a digit. `//` comments run to LF or the
end of input. Definitions appear in order. There are no imports. Keywords,
scalar type names, `get`, `print` and `unit` are reserved.

## Types and declarations

- `u8`: integers from 0 through 255.
- `u32`: integers from 0 through 4,294,967,295.
- `bool`: `true` or `false`.
- `[u8; N]`: a buffer of N bytes, with literal N from 1 through 256.
- `fn(T, ...)->R`: a function value type. Functions can take or return function
  values, but there are no anonymous functions, closures, or recursive types.

A function is `fn name(parameter: Type, ...) -> Type { body }`.
A proof is `proof name(parameter: Type, ...) { boolean_body }`.
Parameter lists can be empty. All function signatures are explicit; expressions
and `let` bindings are inferred. There are no implicit numeric conversions.

Each definition can use earlier ordinary functions, its parameters and
in-scope local bindings.
Proof names are not executable values or assumptions available to other proofs.
Duplicate definitions, duplicate parameters, and local shadowing of visible names
are rejected. Functions cannot refer to themselves or later definitions. This
rules out ordinary recursion; the language has no loop constructs.

`run` and `build` accept either `fn main() -> u32` or the output-only
`fn main() -> unit { print("literal") }`. A numeric main's value is printed as a
decimal line; successful execution exits with status 0 regardless of that value.
An output-only main prints only its literal's UTF-8 bytes, with no added newline.
`check` can check files without a `main` function and never executes output.

`unit` is an entry-point result marker only: it cannot be used in parameters,
function value types, buffers, or ordinary function results. Output main cannot
have parameters, bindings, conditional branches, or a computed message. Its
entire body must be a single `print` call with one double-quoted string literal.
Parentheses around that call are harmless. Strings use JSON escapes (including
`\n`, `\"`, `\\`, and Unicode escapes); invalid escapes, raw newlines, and
unpaired Unicode surrogates are rejected. A literal is not a general expression
and cannot be stored, returned, or passed to another function. Embedded NUL bytes
are supported and printed rather than terminating the message.

Only output main is allowed this effect. Ordinary functions and proofs reject
`print`, even in unreachable branches. Output main is excluded from the callable
type environment, so neither direct nor higher-order calls can introduce output
into proofs or pure functions. This is a restricted entry-point rule, not a
general effect system. Proof checking and native source emission do not execute
the print. Freestanding objects reject output-only main rather than discarding it.

## Expressions

The [expression grammar](grammar.md#syntactic-grammar) defines precedence
and grouping. Bindings are immutable and scoped to the rest of the current
body. A body's final expression supplies its value without a trailing
semicolon or explicit `return`. `let` bindings may appear only at the start
of a function, proof or conditional branch body. Both conditional
branches must have the same type and the condition must have type `bool`.

Decimal integer literals have a `u8` or `u32` suffix. An omitted suffix means
`u32`, with no contextual coercion. Out-of-range literals are errors; negative
literals and unary minus are unsupported. Buffers must contain 1–256 expressions
of type `u8`; all elements are evaluated when the buffer is constructed.

Operators from lowest to highest precedence:

| Operators | Operands / result |
| --- | --- |
| `\|\|` | bool / bool |
| `&&` | bool / bool |
| `==`, `!=` | same scalar type / bool |
| `<`, `>`, `<=`, `>=` | same unsigned integer type / bool |
| `+`, `-` | same unsigned integer type / same type |
| `*`, `/`, `%` | same unsigned integer type / same type |
| unary `!` | bool / bool |
| function call | signature-checked arguments / result type |

Binary operators associate left to right. Evaluation is strict, left to right,
including function arguments and buffer elements. `&&` and `||` short-circuit;
`if` evaluates only the selected branch. A skipped expression is still typechecked.

The reference parser allows up to 256 operations per expression chain.
Each call or binary operator that extends the current expression counts
once. For example,
`f() + 1` uses two operations. Parenthesized expressions, arguments and
higher-precedence right operands have their own chains. A closing delimiter
or an operator belonging to an outer chain ends the count. The parser reports
an error at the 257th operation.

Arithmetic `+`, `-`, and `*` wraps modulo 2^8 or 2^32 at every operation. Division
uses unsigned integer quotient and the corresponding remainder. Division or
remainder by zero traps at the operator. There is no implicit conversion
from a boolean to an integer in source.

`get(buffer, index)` requires a byte buffer and a `u32` index and returns `u8`.
An index at least the buffer length traps at `get`. It never wraps
into the valid index range. There are no references, mutable aliases, or manual
deallocation operations in this subset. All buffer reads remain checked even if
a proof mentions them; no proof-based check elimination is performed.

## Finite proof checking

See [proof foundations and native representation](proofs-and-native.md) for the
logical judgment, erasure rules and native calling contract.

Proof parameters must be `bool` or `u8`. Their domains are the complete scalar
domains; there is no sampling, domain truncation, user axiom, admission, solver,
or unchecked proof term. With no parameters, the proposition is checked once.
A proof with more than 65,536 input tuples is rejected before enumeration.

The checker evaluates the boolean body for every tuple, using the same typed AST
and function definitions as the interpreter. Every case must return true without
a trap. A counterexample includes parameter values. Boolean parameters may be
printed as 0 or 1 in diagnostics; they denote false and true.

The reference checker gives each tuple a budget of 1,000,000 expression
evaluation steps, including called function bodies. A budget failure
leaves the claim unresolved.
Source nesting, expression chains and per-body bindings have explicit limits
(256); typechecking and evaluation depth are limited to 768. Exceeding these
limits is an error, never a verification result. Host resource exhaustion can
also prevent completion. Budgets are an implementation safeguard, not a theorem
about complexity or termination.

Proof declarations are checked afresh before `check`, `run`, `eval`, `emit-rust`,
`object`, and `build`.
The optional check --replay-cache DIR command replays all cases on every hit. Proof declarations are absent from the
emitted Rust, object and executable. They cannot justify arbitrary statements or be used
as runtime data. A successfully checked proposition establishes only that exact
finite proposition under the language's wrapping and trapping semantics. It does
not establish all properties of every function it calls or correctness of `main`.

`check` prints the compiler version, case counts, claim scope, and trust boundary.
`certify` records source-bound case costs after verification. `replay` checks
them with a separate evaluator and the shared frontend. See the
[finite logic and evidence format](finite-logic.md). Record the
source revision and `rustc --version` when reproducing a build; no cache or digest
substitutes for fresh checking.

## Native representation and errors

The native backend emits Rust, compiled by rustc. Scalars map to Rust u8/u32/bool;
buffers are repr(C), Copy structs containing `[u8; N]`. Payload is N bytes with
byte alignment on the tested host. Function values are `extern "C" fn` pointers
with no captured environment. Exported pure functions are named
`vy_fn_<source_name>` and use C calling conventions (no C implementation is used).
There is no stable cross-version ABI or language-level FFI guarantee. Buffers
are copied by value; copying may require memory helpers on some targets.

Arithmetic uses explicit wrapping operations. Temporaries preserve source
evaluation order. Divisors and indices are checked even when proofs are present;
checks are never removed based on an unchecked claim. Native byte reads use
`get_unchecked` only immediately after validating the immutable index against
the exact array length. This small unsafe backend operation is part of the
trusted compiler, not exposed as language syntax.

Hosted `build` generates a native executable with Rust std. `run` compiles then
executes it. Hosted traps exit with status 1 and source line/column on stderr.
The output-only main writes its literal's exact UTF-8 bytes and flushes stdout;
numeric main prints its decimal result and newline. Pure functions/proofs do
not perform I/O. No explicit heap allocation is generated in pure function bodies;
host library behavior, optimizer choices and stack usage are outside that claim.

`eval` is an optional reference path implemented in Rust using u64 scalars masked
to their source widths, buffer vectors and function-definition indices. It uses
hosted allocation and the step limit. Native executables do not depend on this
evaluator and do not use its step budget.

`object` emits a no_std library object without hosted startup/output. It permits
pure libraries with no main and requires an external non-returning
`veyra_trap(line: u32, column: u32)` for failed safety checks. See
`docs/freestanding.md` for the embedding contract, tested Linux/x86_64 integration,
and possible memory/compiler helper dependencies. No mandatory hosted runtime
is imposed on this mode; kernel readiness is not claimed.

The supported target is the installed rustc host. There is no cross-compilation
interface. Native compiler correctness and agreement with the reference
evaluator are tested, not proved. Neither path promises constant time or bounded
stack use.
Frontend rejection produces a nonzero CLI status with a filename, source
caret and help. Hosted traps report the failure class and Veyra line and
column. The object trap ABI passes only the line and column. See the
[outcome definitions](execution.md#outcomes-and-observations) for the
distinction between traps, resource exhaustion, panics and undefined
behavior. The tool provides no sandbox for hostile source or denial-of-service
protection.
