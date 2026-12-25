# Veyra 0.0.2 guide

This is the unreleased guide. Pair the version with a Git commit when
sharing a result. From the checkout root, run `git rev-parse HEAD` and
`./veyra --version`. If they refer to different revisions of the project,
use the guide and compiler from the same checkout. An older guide is
available with `git show REV:docs/guide.md` on revisions containing this
file. Replace REV with the commit you need. Earlier revisions may have
only `docs/language.md`.

## Find a rule

| Question | Source |
| --- | --- |
| Which hosts and tools work? | [Installation](installation.md) |
| What can I write? | [Language reference](language.md) and [precise grammar and typing](grammar.md) |
| Which expressions run, in what order? | [Execution, memory and effects](execution.md) |
| What did I prove? | [Finite logic and replay](finite-logic.md) and [proof foundations](proofs-and-native.md) |
| What can a native caller assume? | [Freestanding integration](freestanding.md) |
| Which changes affect compatibility? | [Conformance rules](conformance.md) and [version history](../CHANGELOG.md) |

## Tutorial 1. Check a program, then run it

Follow [installation](installation.md) and use a shell in the checkout.
The commands below target x86-64 GNU/Linux. Use a fresh working directory
for generated files and stop at unexpected failures.

```sh
set -e
work=$(mktemp -d)
./dev build --offline --locked
./veyra check examples/buffer.vy
./veyra eval examples/buffer.vy
./veyra run examples/buffer.vy
```

The first proof checks all 256 byte values. The second checks all four
pairs of Boolean values. The check command does not execute main.
The evaluator and the compiled program each print 31. Look at
[the source](../examples/buffer.vy) to see why. Index 2 selects the
third byte, 30, and applying increment once produces 31.

## Tutorial 2. Find and repair a false claim

Keep the same shell and use a scratch source file.

```sh
cat > "$work/byte.vy" <<'VY'
fn inc(x: u8) -> u8 { x + 1u8 }
proof grows(x: u8) { inc(x) > x }
VY
if ./veyra check "$work/byte.vy"; then
    echo 'Expected a counterexample' >&2
    exit 1
fi
```

At x = 255 the sum wraps to zero. Decide whether the implementation or
the property should change. For a wrapping counter the intended property
is that subtracting one recovers the input, including at the boundary.

```sh
cat > "$work/byte.vy" <<'VY'
fn inc(x: u8) -> u8 { x + 1u8 }
proof recovers(x: u8) { inc(x) - 1u8 == x }
VY
./veyra certify "$work/byte.vy" -o "$work/byte.vpc"
./veyra replay "$work/byte.vy" "$work/byte.vpc"
```

Replay checks all 256 inputs. The certificate includes the exact source.
Keep it private if the source is private. Reissue it to a fresh path
after editing. The replay interpreter shares the frontend. This claim
covers the source arithmetic only.

## Tutorial 3. Inspect the native boundary

```sh
./veyra object examples/freestanding.vy -o "$work/library.o"
./veyra emit-rust examples/freestanding.vy --freestanding -o "$work/library.rs"
nm -u "$work/library.o"
./dev test --offline --test compiler freestanding_
```

Inspect the generated Rust for the exported `vy_fn_kernel_value` and
the external `veyra_trap`. Check actual undefined symbols for helpers
that the embedding environment must provide. The Linux x86-64 tests
link a static harness, check the result and exercise out-of-bounds and
zero-divisor traps. A real host must supply startup, valid arguments
and a non-returning trap handler. Review the [embedding contract](freestanding.md#embedding-contract)
before changing a signature or target. These tests provide no bare-metal
boot guarantee.
