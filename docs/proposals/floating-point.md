# Floating-point and mixed-precision contract

[BAH-106](https://linear.app/bahdahshin/issue/BAH-106) extends the
[integer proposal](integers.md) for a future language mode. Veyra 0.0.2
rejects decimal points in source expressions and does not expose float
types. Existing u8 and u32 arithmetic keeps its original wrapping rules.

## Reading and rounding a literal

Use ASCII digits. A decimal literal has a whole part, optional fraction
(a dot and one or more digits), optional exponent (e or E, optional sign,
one or more digits), and optional f32 suffix. Require a fraction, exponent
or suffix to distinguish it from an integer. Permit a leading minus as
unary negation in this mode. Reject missing digits, separators, hex floats
and suffixes on the exponent sign. An unsuffixed floating literal has
type f32. A plain integer still defaults to u32.

Read the exact decimal rational and round once to binary32, nearest with
ties to even. Do not parse through binary64 first. Reject finite literals
that round to infinity. Keep gradual underflow through subnormals and
signed zero. Reject implicit conversions, including integer to float.

Thus `1 + 1.1` is a type error. The proposed expression
`1.0f32 + 1.1f32` first rounds the right operand to 0x3f8ccccd.
The exact sum of the two represented values lies halfway between two
binary32 numbers. Choose the even result 0x40066666, exactly
2.099999904632568359375. The short round-trip display is 2.1.

## Strict execution

* Evaluate operands left to right and round each arithmetic operation
  separately. Use IEEE binary32 addition, subtraction, multiplication
  and division with nearest-even rounding and nontrapping exceptions.
  Overflow produces signed infinity. A finite nonzero value divided by
  zero produces the appropriately signed infinity. Zero divided by zero
  and infinity minus itself produce a canonical quiet NaN (0x7fc00000).
* Canonicalize NaNs on arithmetic and numeric conversion. Preserve raw
  storage bits on unmodified copies. Comparisons with NaN are false
  except inequality. Signed zeros compare equal but their signs matter
  for division and conversion. Do not silently flush subnormal values.
* Integer to f32 rounds once. Checked f32 to integer truncates toward
  zero and returns None for a nonfinite or out-of-range truncated result.
  Bit reinterpretation is a separate exact-width operation.
* f16 uses one sign bit, five exponent bits and ten stored fraction bits.
  bf16 uses one, eight and seven respectively. Biases are 15 and 127.
  Convert directly from f32 with nearest-even rounding, including gradual
  underflow and overflow to infinity. Convert finite stored values exactly
  to f32. Use canonical quiet NaNs 0x7e00 and 0x7fc0 respectively.
* Widen f16 and bf16 inputs to f32 before arithmetic. For a dot product,
  round each product then add to a positive-zero f32 accumulator in index
  order. Narrow only on explicit conversion or an explicitly typed store.
  Strict parallel reductions require the specified order. A separately
  named fused operation rounds once. No implicit fusion or reassociation.
* An explicit relaxed mode may permit contraction and a documented
  reduction tree. Record the flags and target in artifacts. Specify error
  tolerances per workload. Relaxation never changes integer semantics or
  grants permission to assume finite values. Reject a strict target that
  cannot implement these semantics.

Keep floating operations out of the finite verifier, including transitive
calls and dead branches, until both evaluator and replay support exact
bit semantics. In the future mode diagnose the first unsupported use at
its source span. Reject float binders independently. The current frontend
tests pin rejection and retention of wrapping integer proofs.

## Boundary oracle

Run `rustdoc --test --edition 2021 docs/proposals/floating-point.md`.
The model uses an integer shift and ties-to-even increment for narrowing
positive binary32 values. An independent binary64 reconstruction gives
exact endpoints and midpoints for every adjacent finite positive pair
in both storage formats. Check the midpoint and the binary32 neighbors
on both sides, including the subnormal to normal transition. Sign is
handled independently. This checks the proposed format, without claiming
native Veyra floating-point execution.

```rust
fn narrow(x: f32, bits: u32, bias: i32) -> u16 {
    let raw = x.to_bits();
    let sign = ((raw >> 16) & 0x8000) as u16;
    let inf = ((2 * bias + 1) << bits) as u16;
    if x.is_nan() { return inf | (1 << (bits - 1)) }
    if x.is_infinite() { return sign | inf }
    let exp = ((raw >> 23) & 255) as i32;
    let sig = (raw & 0x7fffff) | (u32::from(exp != 0) << 23);
    let dest = exp.max(1) - 127 + bias;
    if dest > 2 * bias { return sign | inf }
    let shift = 23 - bits + (1 - dest).max(0) as u32;
    if shift > 24 { return sign }
    let base = sig >> shift;
    let tail = sig - (base << shift);
    let half = 1 << (shift - 1);
    let up = tail > half || (tail == half && base & 1 == 1);
    let value = (((dest - 1).max(0) as u32) << bits) + base + u32::from(up);
    sign | value as u16
}
for (bits, bias, inf) in [(10, 15, 0x7c00u16), (7, 127, 0x7f80u16)] {
    let exact = |code: u16| {
        let exponent = (code >> bits) as i32;
        let fraction = (code % (1 << bits)) as f64 / (1 << bits) as f64;
        (if exponent == 0 { fraction } else { 1.0 + fraction })
            * 2f64.powi(exponent.max(1) - bias)
    };
    for lo in 0..inf-1 {
        let mid = ((exact(lo) + exact(lo + 1)) / 2.0) as f32;
        let key = mid.to_bits();
        for (value, code) in [(key - 1,lo), (key,lo + (lo & 1)), (key + 1,lo + 1)] {
            let x = f32::from_bits(value);
            assert_eq!(narrow(x,bits,bias), code);
            assert_eq!(narrow(-x,bits,bias), code | 0x8000);
        }
    }
    assert_eq!(narrow(-0.0,bits,bias),0x8000);
    assert_eq!(narrow(f32::MAX,bits,bias),inf);
    assert_eq!(narrow(f32::NAN,bits,bias),inf | (1 << (bits-1)));
}
assert_eq!(narrow(65504.0,10,15),0x7bff);
assert_eq!(narrow(65520.0,10,15),0x7c00);
assert_eq!((1.0f32 + 1.1f32).to_bits(),0x40066666);
assert_eq!("1.1e0".parse::<f32>().unwrap().to_bits(),0x3f8ccccd);
```
