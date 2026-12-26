# Core byte utilities for Veyra 0.0.2

This candidate uses the existing value-only subset. Copy the declarations
before the caller or concatenate source files. There is no import step.
Keep the proofs to recheck the combined file.

```sh
./veyra check library/core/bytes.vy
./veyra object library/core/bytes.vy -o bytes.o
```

| Function | Contract |
| --- | --- |
| low_nibble, high_nibble | Return bits 0–3 or 4–7 as a byte using remainder or division. |
| join_nibbles | Use the low four bits of each argument, high half first. |
| ascii_upper | Map ASCII a–z to A–Z. Preserve every other byte, including non-ASCII input. |
| map_pair | Call the supplied function on each byte in order. A callback trap propagates. |
| pair_at_or | Read positions 0 and 1. For any other index return the already evaluated fallback. |
| divide_byte | Return [1, quotient] on success and [0, 0] on division by zero. Inspect the first byte to distinguish success with quotient zero. |

All buffers have fixed inline storage. No allocation or mutable alias
is required by the source functions. The compiler can copy by-value
arguments. This contract covers pairs only. Dynamic views, general
iteration and a typed Result require language extensions.

The file rechecks every byte for splitting and uppercasing stability
and all dividend/divisor pairs for the tagged division contract.
Run `./dev test --offline --test api` for API boundary examples.
