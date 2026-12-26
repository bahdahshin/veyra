# Structured diagnostics for Veyra 0.0.2

Use `./veyra check FILE --json` for a machine-readable first diagnostic.
Append `--hosted` or `--freestanding` to check emission for that mode too.
An emission probe constructs and discards Rust source after verification.
It does not invoke rustc, run code, write an artifact or test a linker.

For example, `./veyra check examples/buffer.vy --json --hosted` prints

```json
{"format":"veyra-diagnostics-v1","file":"examples/buffer.vy","diagnostics":[]}
```

Read a single JSON object from stdout and check process status. A successful
check exits 0. Rejection exits 1 with one diagnostic. A usage error, failed
source read or process failure can leave no JSON and a diagnostic on stderr.
Never interpret an empty stream as success. For an obligation-by-obligation
report, use the separate [proof feedback mode](proof-feedback.md).

A diagnostic has a stable code and category, one-based line and column,
a message, help and an array of related locations in the same file. Each
related location carries a message, line and column. Duplicate declarations
point to the first declaration. An unavailable name can point to a later,
proof-only or otherwise inaccessible definition. A trap in a callee points
back to the proof that required its evaluation. The array is empty when
no such site is known. Missing hosted entry uses the file start.

| Code | Category | Meaning |
| --- | --- | --- |
| VY1001 | syntax | Tokenization or parsing failed |
| VY2001 | type | Typing, domain or purity rule failed |
| VY2002 | type | Duplicate top-level declaration |
| VY2003 | type | Unknown or unavailable name |
| VY3001 | proof | Evaluation failed, including traps |
| VY3002 | proof | A counterexample returned false |
| VY4001 | resource | Nesting, chain, bindings, proof cases or evaluation budget exceeded |
| VY5001 | backend | Requested emission mode rejected the checked program |

Codes retain these meanings within v1. Consumers should handle new codes
by category and ignore unknown fields. Messages, help and related-site
labels may evolve. A resource failure leaves the claim unresolved.

The CLI uses the existing checker first. On rejection it repeats parsing
and, if needed, typing to identify the phase without re-running the proof.
The library currently supplies textual errors. Specialized codes and
secondary sites use known message patterns, so changes to those messages
require running `./dev test --offline --bin veyra diagnostics` and reviewing
this mapping. New unrecognized failures use the phase's generic code.
