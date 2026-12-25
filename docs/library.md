# Veyra 0.0.2 cookbook and library index

Search this checkout offline with a literal word, phrase or operator.
The results include the file name, line number and matching line in
the guides and example sources. Searches ignore case. Use quotes for
spaces or shell punctuation.

```sh
scripts/lookup 'division'
scripts/lookup 'fn bump'
scripts/lookup '[u8; 2]'
```

## Pick a complete example

Run commands from the repository root. Start with
`./veyra check examples/division.vy`, then try
`./veyra run examples/division.vy`. The second command prints `1`
because the fallback was selected. For the two libraries use
`./veyra object examples/saturating.vy -o bump.o` or substitute
`examples/freestanding.vy` and another output name.

| Task and keywords | Example | Cases per proof | Hosted output |
| --- | --- | --- | --- |
| Hello world, print, newline, unit | [greeting](../examples/greeting.vy) | none | Hello, Veyra! |
| Guard division by zero, quotient and remainder | [division](../examples/division.vy) | 256 | 1 |
| Return a function and compose it twice | [function-choice](../examples/function-choice.vy) | 2 | 40 |
| Return a fixed byte array and check a read | [packet](../examples/packet.vy) | 256 | 99 |
| Higher-order apply, let, buffer selection | [buffer](../examples/buffer.vy) | 256 and 4 | 31 |
| Maximum of two bytes and wrapping addition | [arithmetic](../examples/arithmetic.vy) | 65,536 | 1 |
| Saturating increment at the u8 boundary | [saturating](../examples/saturating.vy) | 256 and 1 | library |
| Export functions and link a trap handler | [freestanding](../examples/freestanding.vy) | 256 and 1 | library |

## Reuse a function

Veyra has no imports or standard library packages. To reuse one of these
helpers, copy its definition and any dependencies into your file before
the first call. Include the relevant proofs and check the edited file.
A hosted application has one `main`. A freestanding library can omit it.

| Signature or operation | Contract and location |
| --- | --- |
| `get(bytes, i)` | Built-in. Accepts a byte buffer and a u32 index. Traps when the index reaches the length. See [expressions](language.md#expressions). |
| `print("literal")` | Built-in. Writes exactly the literal bytes in [hosted output main](language.md#types-and-declarations). |
| `quotient_or(n: u8, d: u8, fallback: u8) -> u8` | Returns the fallback at zero. The [example proof](../examples/division.vy) fixes the numerator at 42 and checks every divisor. |
| `read_or_zero(bytes: [u8; 2], i: u32) -> u8` | Returns zero outside the two-byte packet. The [round trip](../examples/packet.vy) exercises indices 1 and 2 for every payload. |
| `twice(f: fn(u32)->u32, n: u32) -> u32` | Evaluates f twice. The [choice example](../examples/function-choice.vy) supplies two named functions and checks both on 10. |
| `bump(x: u8) -> u8` | Clamps the increment at 255. The [library](../examples/saturating.vy) checks the upper boundary and that the result never decreases. |

See [proof replay](finite-logic.md) for portable evidence and
[freestanding integration](freestanding.md) for the caller contract.
