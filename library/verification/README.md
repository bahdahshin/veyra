# Reusable verification predicates

The [pair library](pairs.vy) expresses its contract independently of the
implementation. A sorted output must be ordered **and** a permutation of
its input. A constant pair can satisfy ordering alone. Returning the input
unchanged can satisfy permutation alone.

```sh
./veyra check library/verification/pairs.vy
dir=$(mktemp -d)
./veyra certify library/verification/pairs.vy -o "$dir/pairs.vpc"
./veyra replay library/verification/pairs.vy "$dir/pairs.vpc"
```

The first claim covers all 65,536 ordered byte inputs. The second checks
the 256 duplicate pairs explicitly. The input variables encode every
possible two-byte value because each component ranges independently.

Reuse the predicates by placing the definitions before another algorithm
in a single file. For example, append the following declarations.

```text
fn order_again(x: u8, y: u8) -> [u8; 2] {
    if y < x { [y, x] } else { [x, y] }
}
proof other_order_correct(x: u8, y: u8) {
    pair_sort_spec(x, y, order_again(x, y))
}
```

Predicates are ordinary pure functions. They can also execute at runtime.
Only proof declarations are erased. Their names cannot be called or taken
as axioms. Each reuse checks the postcondition from scratch. For partial
operations put guards directly in the proof with short-circuit operators,
since a Boolean function would evaluate both arguments before calling it.

Run `./dev test --offline --test lemmas` to check the positive claims and
both intentionally defective orderings.
