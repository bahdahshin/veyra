# Veyra 0.0.2 grammar, names and types

See [O1 refinement arguments and finite checks](o1.md) for the scope of the evidence.

This specification defines which UTF-8 source files `parse` accepts and which
parsed programs `typecheck` accepts in [the Rust frontend](../src/lib.rs).
[Proof verification and execution](language.md#finite-proof-checking) impose
further checks. For example, `proof p() { false }` parses and typechecks,
then fails verification.

## Lexical grammar

In the grammars below, single quotes enclose literal characters without escape
processing. Juxtaposition means sequence, `|` choice, parentheses grouping,
`?` zero or one, `*` zero or more and `+` one or more. A range `a..b` includes
both endpoints. `scalar` is one Unicode scalar value. The input must be valid
UTF-8. No normalization or case folding occurs.

### Standalone grammar files

Tools can read [lexical EBNF](../grammar/lexical.ebnf) starting at
`source`, then [token EBNF](../grammar/program.ebnf) starting at
`program`. Both use the notation above. Each production begins on a
new line with an ASCII rule name and `::=`. Indented lines beginning
with `|` continue the rule. Outside quoted literals, `U+HHHH` names a
scalar by hexadecimal code point and `-` subtracts a set of complete
matches. The only external symbols are `scalar` and the synthetic `EOF`.

Apply longest match before classifying words. The token grammar consumes
`integer` (including `decimal`), `decimal`, `id` and `string` as defined by
the lexical grammar. The reference parser also enforces the
[side conditions](#parser-side-conditions), including numeric ranges
and resource limits. Production syntax alone cannot establish types.
Run `./dev test --offline --test o1` to check both files against this
reference and run the predictive parser built from the token EBNF.

```text
source     ::= (space | comment | token)*
space      ::= U+0009 | U+000A | U+000C | U+000D | U+0020
comment    ::= '//' nonLF*
nonLF      ::= scalar - U+000A
token      ::= word | integer | quoted | punct
word       ::= initial (initial | digit)*
initial    ::= 'A'..'Z' | 'a'..'z' | '_'
digit      ::= '0'..'9'
decimal    ::= digit+
integer    ::= decimal ('u8' | 'u32')?
punct      ::= '->' | '==' | '!=' | '<=' | '>=' | '&&' | '||'
             | '(' | ')' | '{' | '}' | '[' | ']' | ',' | ';' | ':'
             | '+' | '-' | '*' | '/' | '%' | '<' | '>' | '=' | '!'
quoted     ::= '"' (plain | '\' scalar)* '"'
plain      ::= scalar - (U+0022 | U+005C | U+000A | U+000D)
```

At each position `lex` takes the longest match, discards spaces and comments,
and rejects unmatched input. In particular, `//` starts a comment even
immediately after an operand. It ends at LF or end of input. A lone CR
does not end it. A number consumes all initial digits and any immediately
following `u8` or `u32` suffix, even before another word. Thus `1u8x` yields
`1u8` then `x`, while `1 u8` yields `1` then `u8`. Neither is one expression.
The lexer appends a single synthetic `EOF` token.

Classify each whole word by exact spelling. An `id` is any `word` except
these reserved words, which are terminals in the syntax below.

```text
reserved   ::= 'fn' | 'proof' | 'let' | 'if' | 'else' | 'true' | 'false'
             | 'get' | 'print' | 'bool' | 'u8' | 'u32' | 'unit'
id         ::= word - reserved
```

`_`, `_1`, `main` and `True` are ordinary identifiers. `_` binds a name.

### String validation

`quoted` describes how the lexer finds the closing quote. The only use of
this token, the argument of `print`, must also satisfy `string`. The parser
calls `decode_string` on the whole token.

```text
string     ::= '"' (raw | escape)* '"'
raw        ::= scalar - (U+0022 | U+005C | U+0000..U+001F)
escape     ::= '\' ('"' | '\' | '/' | 'b' | 'f' | 'n' | 'r' | 't' | 'u' code)
code       ::= nonD hex hex hex | d '0'..'7' hex hex
             | d high hex hex '\' 'u' d low hex hex
d          ::= 'd' | 'D'
nonD       ::= digit | 'a'..'c' | 'A'..'C' | 'e'..'f' | 'E'..'F'
high       ::= '8' | '9' | 'a' | 'A' | 'b' | 'B'
low        ::= 'c'..'f' | 'C'..'F'
hex        ::= digit | 'a'..'f' | 'A'..'F'
```

The first three escapes denote the escaped character. The next five denote
backspace, form feed, LF, CR and tab respectively. `\u` consumes four hex
digits as a UTF-16 code unit. A high surrogate `D800..DBFF` must be immediately
followed by a second `\u` escape for a low surrogate `DC00..DFFF`. Decode the
pair as one scalar. Reject all unpaired surrogates. Other code units denote
their own scalar, including `\u0000`. Raw scalars are copied unchanged.

## Syntactic grammar

The start symbol is `program`. Each quoted terminal in this grammar denotes
one complete token. `decimal` here means an unsuffixed integer token. `string`
is a validated single token. Whitespace and comments may separate tokens.
Lists permit no trailing comma.

```text
program    ::= definition* EOF
definition ::= 'fn' id '(' params? ')' '->' (type | 'unit') block
             | 'proof' id '(' params? ')' block
params     ::= param (',' param)*
param      ::= id ':' type
type       ::= 'bool' | 'u8' | 'u32' | '[' 'u8' ';' decimal ']'
             | 'fn' '(' types? ')' '->' type
types      ::= type (',' type)*
block      ::= '{' binding* expr '}'
binding    ::= 'let' id '=' expr ';'

expr       ::= andExpr ('||' andExpr)*
andExpr    ::= equality ('&&' equality)*
equality   ::= order (('==' | '!=') order)*
order      ::= sum (('<' | '<=' | '>' | '>=') sum)*
sum        ::= product (('+' | '-') product)*
product    ::= prefix (('*' | '/' | '%') prefix)*
prefix     ::= '!' prefix | postfix
postfix    ::= primary ('(' args? ')')*
args       ::= expr (',' expr)*
primary    ::= integer | 'true' | 'false' | id | 'get'
             | '(' expr ')' | '[' args ']'
             | 'if' expr block 'else' block
             | 'print' '(' string ')'
```

Each binary level folds left. Repeated calls also fold left, so `!f()(x)`
means `!((f())(x))`. A conditional is a primary, so `if c { f } else { g }(x)`
calls the selected function. Grouping disappears from the syntax tree.
A block folds its bindings from right to left around the final expression,
so `{ let x = a; let y = b; c }` becomes `Let(x, a, Let(y, b, c))`.
An empty program is legal. A block or buffer literal must contain a value.

### Parser side conditions

Literal ranges and buffer lengths are language rules. The remaining counters
are [reference safeguards](conformance.md#limits).

- Read digits in base ten, allowing leading zeros. A type length must be in
  `1..256`. An integer literal with suffix `u8` must fit `0..255`. Other
  integer literals must fit `0..4294967295`. These checks precede inference.
- Each block has at most 256 bindings. Source depth starts at 0 for each
  declaration's block and each top-level parameter or result type. Reject
  depth above 256. Add one when descending to a function type's parameter
  or result, a block's initializer or final expression, a grouped or negated
  operand, a condition or branch block, a buffer element, a call argument or
  a binary right operand. Siblings start at the same depth.
- Each invocation of `Parser::tail` accepts up to 256 operations. To count
  them, give `||` through `* / %` the binary levels 1 through 6 in grammar
  order. Start an expression with minimum level 0, a negation operand with
  7 and a binary right operand with the operator's level plus one.
  After the initial operand, count each call or binary operator meeting the
  minimum once in that invocation. Calls always qualify. Parse arguments,
  grouped expressions and right operands with their own counters. A closing
  delimiter, separator, EOF or lower-level operator ends the chain without
  incrementing the counter. The 257th operation fails at its own token.
  The count spans precedence levels within an invocation, so `f() * x + y`
  costs three and `x + f() * y` costs one in the outer chain and two on the
  right.

## Canonical types and equality

Let `T` be the least set of **value types** closed under these rules.

```text
Bool, U8, U32 ∈ T
1 ≤ n ≤ 256, n integral                 ⇒ Buf(n) ∈ T
k ≥ 0, A₁,…,Aₖ ∈ T, R ∈ T              ⇒ Fn([A₁,…,Aₖ], R) ∈ T
```

The source types `bool`, `u8` and `u32` map to the corresponding scalar
constructors. `[u8; N]` maps to `Buf(n)` for the decimal value `n` of `N`.
For `fn(T₁,…,Tₖ)->U`, recursively form the parameter types in order and
the result type to obtain `Fn([A₁,…,Aₖ], R)`. A declaration's parameter
names play no part in its function type. `unit` maps to a separate result
marker `Unit`, excluded everywhere inside value types. A proof's implicit
result is `Bool`.

The canonical source spelling uses lowercase scalar names, decimal lengths
without leading zeros and no spaces, for example `fn([u8;2],bool)->u8`.

Canonical equality `≡` is structural, as in [`Type` and `require`](../src/lib.rs).

- Each scalar and `Unit` equals only itself. Distinct constructors differ.
- `Buf(n) ≡ Buf(m)` exactly when `n = m`. Thus `[u8;02]` and `[u8;2]` agree.
- `Fn(A, R) ≡ Fn(B, S)` exactly when the lists have equal length, every
  corresponding pair of parameters is equal under `≡` and `R ≡ S`.

There is no subtyping, coercion or polymorphic instantiation. Type equality
applies to buffers and functions even though source `==` cannot compare
their values.

## Namespaces, visibility and declaration checking

One file is one ordered sequence of definitions. There are no imports,
visibility modifiers, overloads or user-defined type names. Maintain a set
`D` of definition names and a map `G` from visible function names to
canonical value types. Start both empty. [`typecheck`](../src/lib.rs)
processes each definition as follows.

1. Require its name `f` to be absent from `D` and add it to `D`. Functions,
   proofs and output-only `main` share this uniqueness check.
2. Start the local value environment `Γ` as a copy of `G`. For each parameter
   `x : A` in order, require `x ∉ dom(Γ)` and extend `Γ` with `x ↦ A`.
   Only this body sees the parameters.
3. Apply exactly one row of the following table. Discard the local environment
   afterwards. Only a successful ordinary function extends `G`.

| Definition | Required check | Change to `G` |
| --- | --- | --- |
| Ordinary function with result `R ∈ T` | Its block synthesizes a type equal to `R`. | Add `f ↦ Fn([A₁,…,Aₖ], R)`. |
| Proof | Its block synthesizes `Bool`. Each parameter type is `Bool` or `U8`. The product of domain sizes (2 or 256 respectively) is at most 65,536. The empty product is 1. | None |
| Function with result `Unit` | Its name is `main`, its parameter list is empty and its block reduces by grouping removal to exactly `Print(string)`. The root receives `Unit`. | None |

Lookup uses `Γ` alone. A local cannot hide a visible function, parameter
or earlier binding. A name in `D` alone is **not** a value binding.
For example, in `fn f(f: u8) -> u8 { f }` the occurrence denotes the parameter.
Earlier proof names, the current definition's name and names of later
definitions may likewise be used as fresh locals. There are no recursive
or forward function references. The two branches of an `if` inherit the
same environment independently. Neither exports its bindings.

An ordinary function called `main` is visible like any other ordinary function.
`check` requires no entry point. Hosted emission and `eval` additionally
require a parameterless non-proof `main` returning `U32` or `Unit`.
Freestanding emission excludes the output-only form. The [backend](../src/backend.rs)
emits non-proof definitions under `vy_fn_<name>`. These external names
introduce no source-level bindings.

## Expression typing and inference

Write `Γ ⊢ e ⇒ A` when [`infer`](../src/lib.rs) synthesizes the unique type
`A` for a pure expression `e`. In the table, `t(e)` means the synthesized
type in the same `Γ`, `N` ranges over `U8, U32` and `S` over `Bool, U8, U32`.
Repeated type variables must agree under `≡`. Every listed premise must
succeed. Missing rules, failed lookup, arity errors and unequal required
types reject the expression. A declared or expected type only checks the
result of inference, never changes it.

| Expression | Premises | Result |
| --- | --- | --- |
| `true`, `false` | — | `Bool` |
| Integer | Suffix `u8` | `U8` |
| Integer | Suffix `u32` or absent | `U32` |
| Name `x` | `x ∈ dom(Γ)` | `Γ(x)` |
| `[e₁,…,eₖ]` | `1 ≤ k ≤ 256` and every `t(eᵢ) ≡ U8` | `Buf(k)` |
| `Let(x, v, b)` | `x ∉ dom(Γ)`, `t(v) ≡ A` and `Γ[x ↦ A] ⊢ b ⇒ B` | `B` |
| `if c { a } else { b }` | `t(c) ≡ Bool` and both desugared blocks have type `A` | `A` |
| `!a` | `t(a) ≡ Bool` | `Bool` |
| `a && b`, `a \|\| b` | Both operands have type `Bool` | `Bool` |
| `a + b`, `a - b`, `a * b`, `a / b`, `a % b` | Both operands have type `N` | `N` |
| `a < b`, `a <= b`, `a > b`, `a >= b` | Both operands have type `N` | `Bool` |
| `a == b`, `a != b` | Both operands have type `S` | `Bool` |
| `f(e₁,…,eₖ)` | `t(f) ≡ Fn([A₁,…,Aₖ], R)` and every `t(eᵢ) ≡ Aᵢ` | `R` |
| `get(b, i)` | Callee is the name `get`, `t(b) ≡ Buf(n)` and `t(i) ≡ U32` | `U8` |

A `let` name has no scope in its own initializer. Both conditional branches and
both operands of short-circuit operators are checked even when one cannot
execute. Inference starts at depth 0 on the block's desugared root and
increments by one on every recursive call. The reference checker
stops above depth 768 as a safeguard.

The `get` rule takes priority over ordinary application. It checks only the
two arguments. Grouping removal makes `(get)(b, i)` equivalent. A bare
`get` has no type and cannot be passed as a function value. The index
need not be statically in range. `Print` has no pure typing rule, even in
dead code. Only the special declaration rule above admits it.

### Worked example

```veyra
fn first(xs: [u8;02]) -> u8 { (get)(xs, 0) }
fn apply(f: fn([u8;2])->u8, xs: [u8;2]) -> u8 { f(xs) }
proof head(x: u8) {
    let pair = [x, 0u8];
    apply(first, pair) == x
}
```

The index `0` synthesizes `U32`. Both spellings of the length give `Buf(2)`,
so `first` matches the first parameter of `apply`. The binding `pair` gets
`Buf(2)`. The call returns `U8` and equality with `x` yields `Bool`. Replacing
`0u8` with `0` fails buffer element typing. Replacing the index with `0u8`
fails the index rule.

## Scope and gaps

These rules specify acceptance of source programs, assuming sufficient host
resources. They do not specify diagnostic wording or which of multiple errors
is reported first. The [frontend tests](../tests/frontend.rs) exercise the
rules against the compiler. Equivalence of the grammar and inference rules
to all Rust executions, type soundness and termination are unproved. Successful
typing alone does not establish trap freedom or truth of a proof. The
[finite verifier](language.md#finite-proof-checking) checks the latter
separately.
