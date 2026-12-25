# Finite proof feedback

Use `./veyra check examples/buffer.vy --proof-json` to inspect each
obligation. The ordinary `check` output is unchanged. Redirect stdout to
capture one JSON object and keep stderr visible for the source caret and
suggested correction. Check the command's exit status even when the JSON
is well formed.

For example, save the following as `wrap.vy`.

```text
proof wrap(x:u8){x+1u8>x}
```

Running `./veyra check wrap.vy --proof-json` fails on the last byte. Adding
one to 255 wraps to zero. The following fields explain the failure.

* The obligation reports `"status":"false"`, `"passed":255` and `"total":256`.
* Its `case` reports `"rank":255`, `"bindings":{"x":255}` and
  `"reason":"returned_false"`.
* The stderr diagnostic uses the human-readable case number 256 of 256.

## Format veyra-proof-v1

The top-level fields are `format`, compiler `version`, `scope` (finite),
`user_axioms` (zero) and `obligations` in declaration order. A typechecked
program with no proof declarations has an empty array. Parse and type
errors, including unsupported binder domains, fail before the report.

Each obligation has a `proof` name, one-based `line` and `column` for the
declaration name, `passed` (successful assignments), `total` (full domain
size) and `status`.

| Status | Meaning |
| --- | --- |
| verified | Every assignment returned true. |
| false | The predicate returned false on the reported assignment. |
| trap | Evaluation encountered a zero divisor or invalid index. |
| unresolved | Evaluation stopped before determining the result. |
| skipped | An earlier obligation failed. This one was never evaluated. |

The first false, trapped or unresolved obligation has a `case` object.
Its `rank` is zero-based in [finite assignment order](tuples.md).
The `bindings` object maps parameter names to JSON Booleans and byte
numbers. It is empty for a closed predicate. The case `line` and `column`
identify the predicate root or failing expression, including failures in
a called function. The `steps` count includes an attempted visit that
exceeded the budget. The `reason` field distinguishes `returned_false`,
`zero_divisor`, `index_out_of_bounds`, `step_limit`, `depth_limit` and
`evaluation_error`. Only a false result refutes the predicate by a
Boolean counterexample. A trap also violates the requirement to return
true. An exhausted budget leaves the claim open.

The command exits successfully only for a typechecked file with all
obligations satisfied. It shares the reference evaluator and certificate
assignment decoder and uses a fresh visit budget per tuple. Reports cannot
authorize code generation. See [finite logic](finite-logic.md) for the
trust assumptions and separate certificate replay command.
