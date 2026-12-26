# Specify readable explicit typing and test a migration fixture

## One spelling per task

Keep function parameters, results and local declarations explicit in
the next language mode. Default to pure functions, immutable bindings
and value-producing expressions. Use short names for indices and
descriptive names for transformations. Put four spaces under each
opening brace. Break after a binding or match arm. Keep a proof beside
the helper it checks, outside the execution path. The current compiler
requires explicit signatures and infers local bindings.

Read [current.vy](current.vy) beside [explicit.txt](explicit.txt).
Both examples map a byte through two functions, select a branch, visit
each byte in a pair and state a proof independent of main. In 0.0.2
the line `let total = sum_pair([1u8, 2u8]);` gets its local type
from the initializer. The proposed spelling `let total: u8 = sum_pair([1u8, 2u8]);`
makes overflow width visible. Keep the colon before a type, the arrow
before a function result and the semicolon separating a binding from
the next expression. Remove redundant grouping around a complete call.
Keep the final expression without an extra return keyword.

A separate program in either spelling can use a one-line entry point.

```text
fn main() -> unit { print("Hello, world!\n") }
```

### Proposed examples

These snippets depend on future language work. Do not feed them to the
0.0.2 compiler.

* [BAH-106](../../docs/proposals/floating-point.md) keeps integer and
  floating operations distinct. Replace `1 + 1.1` with
  `1.0f32 + 1.1f32`. The shortest round-trip display is 2.1.
* [BAH-94](../../docs/proposals/functional.md) and
  [BAH-85](../../docs/proposals/ownership.md) introduce typed results,
  exhaustive matching and loans. For example:

```text
fn bumped_or_zero(input: &[u8], index: usize) -> u8 {
    let item: Result<u8, Bounds> = checked_read(input, index);
    match item {
        Ok(x) => bump(x),
        Err(_) => 0u8
    }
}
```

Removing Err leaves an uncovered case. Taking an exclusive loan of
input while a later checked read still needs the shared loan conflicts.
Finish the shared read before requesting exclusive access.

* [BAH-107](https://linear.app/bahdahshin/issue/BAH-107) and
  [BAH-108](../../docs/proposals/gpu-kernels.md) keep dimensions,
  transfers, placement and completion visible.

```text
let scores: Tensor<f32, [2, 4], Cpu> = matmul(x, weights);
let device_scores: DeviceBuffer<f32> = upload(scores, queue);
let done: Event = launch(scale, queue, groups, device_scores);
wait(done)
```

### Diagnostic design targets

| Source fragment | Message |
| --- | --- |
| `fn f(x: u8) -> u8 { x + 1 }` | 1:23 Expected u8, found u32. Write 1u8. |
| `fn f() -> u32 { 1` | 1:18 Expected closing brace. Add } after the result. |
| `matmul(a, b)` with shapes [2,3] and [2,4] | 1:11 Right operand begins with 2. Supply a [3,4] matrix for this left operand. |

## Validation boundaries

The Rust prototype supports a line-oriented fixture subset. It requires
typed scalar parameters, a declared result and a typed local at the start
of each binding line. It strips the proposed local annotation and checks
the inferred type on that exact line. The regression compares signatures,
proof reports and output for both spellings, exercises missing annotations
and checks formatter stability. This is neither a new language mode nor a
migration tool for arbitrary files.

## Usability protocol

Recruit three or more Python programmers unfamiliar with Veyra. Give
each the two files in alternating order. Without coaching, ask them to
predict the main output, change the two input bytes to 2 and 3 and
repair an unsuffixed unit increment. Record anonymous participant ID,
order, predictions, edit result, diagnostic and hesitation locations.
Revise any point where at least two readers hesitate. Repeat that task
with fresh equivalent values and retain before and after observations.
No human sessions have been conducted.

From the repository root, run `./dev build --offline --locked` then `checks/bah-112/run` with the pinned Rust toolchain on PATH.

## Ownership and matching controls

These Rust controls demonstrate intended acceptance and rejection
outcomes. They do not assert support for borrowing or patterns in Veyra.

```rust
fn bump(x: u8) -> u8 { x.wrapping_add(1) }
fn read(input: &[u8], index: usize) -> Result<u8, ()> {
    input.get(index).copied().ok_or(()).map(bump)
}
let value = |i| match read(&[41], i) { Ok(x) => x, Err(()) => 0 };
assert_eq!(value(0), 42);
assert_eq!(value(1), 0);
```

```compile_fail,E0502
let mut bytes = [41u8];
let shared = &bytes;
let exclusive = &mut bytes;
exclusive[0] = 42;
assert_eq!(shared[0], 41);
```

```compile_fail,E0004
let result: Result<u8, ()> = Ok(4);
match result { Ok(x) => println!("{x}") }
```
