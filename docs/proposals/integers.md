# Machine integers and byte conversions

BAH-83 design decision for a future language revision. The
[current language](../language.md) supports only unsigned 8- and 32-bit
integers. The following rules define the proposed extension.

## Type and target contract

Add u16, u64 and i8, i16, i32, i64. These cover common binary formats
and signed differences. Defer wider types until their lowering costs
and freestanding helper dependencies are specified. Signed values use
two's complement with no padding. Use usize for lengths and isize for
relative displacements. Both are distinct from fixed widths even when
their sizes agree. An address-sized integer carries no access permission.

Each target description supplies address width (32 or 64), byte order
and scalar ABI alignments. A build without this information rejects
target-sensitive operations. Record the target description in any
future evidence that uses it. Size is in octets, alignment a positive
power of two dividing size. For example a u64 occupies eight bytes on
both targets even if its ABI alignment differs. Expose size_of<T> and
align_of<T> as compile-time usize constants for sized types.

## Expressions

Require explicit types on parameters, results and new local declarations.
Keep unsuffixed integer literals u32. Require a suffix for other widths,
including signed negative literals. Range-check the whole signed literal
so the minimum value is expressible. Reject mixed operands, including
u32 with usize. There are no numeric promotions or Boolean conversions.

For a width w, compute in mathematical integers and interpret the low
w bits in the destination type. Addition, subtraction, multiplication
and signed negation use this wrapping rule in every build profile.
Use truncation toward zero for division. The remainder has the dividend's
sign when nonzero. Trap on a zero divisor or signed MIN divided by -1,
including the corresponding remainder expression. The latter rule keeps
both operations consistent on hardware that computes them together.

| Operation family | Result on overflow | Example at 127i8 + 1i8 |
| --- | --- | --- |
| wrapping add, subtract, multiply, negate | Low w bits | -128i8 |
| checked arithmetic | Option<T>, absent on overflow or invalid division | None |
| saturating add, subtract, multiply, negate | Closest representable endpoint | 127i8 |
| overflowing add, subtract, multiply, negate | Wrapped value and overflow flag | (-128i8, true) |

Offer named variants to keep overflow visible at call sites. Reserve
negation for signed types. Division and remainder offer only ordinary
and checked forms. A checked failure returns a value and never evaluates
an invalid machine instruction.

* AND, OR, XOR and complement operate on exactly w bits. Keep logical
  short-circuit operators separate. Bitwise binary operands are strict.
* Use a u32 shift count. Counts at least w trap, including w itself.
  Checked shifts return None for these counts. A valid left shift
  discards high bits. A right shift extends the sign bit for signed
  inputs and shifts in zeros otherwise.
* Widen explicitly when the full source range fits. Otherwise require
  checked conversion or explicit low-bit truncation. For example,
  checked i16 to u8 rejects -1, while truncating it yields 255.
  Same-width signed reinterpretation preserves the bits.

## Byte boundary and validation

Provide explicit little- and big-endian conversions between an integer
and an exact-length byte array. A signed value uses its unsigned bit
pattern. Reject a different length statically. Native-endian operations
require a target and must never determine a portable wire format.
These conversions read bytes individually or copy them into aligned
storage. They never create an unaligned typed reference.

Adding a machine type does not authorize a new proof binder. Extend the
typechecker, reference evaluator, replay kernel and both backends together
before accepting any new operation in proofs. Test exact-width edge values,
rejected mixed types, traps in evaluated branches and skipped traps in dead
branches. Compare native results with the mathematical rules above.

### Executable design checks

Run `rustdoc --test --edition 2021 docs/proposals/integers.md`.
This independent Rust model exercises all signed byte pairs and representative
boundary conversions. It tests the decision table, without adding Veyra syntax.

```rust
for a in i8::MIN..=i8::MAX {
    for b in i8::MIN..=i8::MAX {
        let sum = i16::from(a) + i16::from(b);
        let fits = i8::try_from(sum).ok();
        assert_eq!(a.checked_add(b), fits);
        assert_eq!(a.overflowing_add(b), (sum as i8, fits.is_none()));
        assert_eq!(a.saturating_add(b), sum.clamp(-128, 127) as i8);
        let invalid = b == 0 || (a == i8::MIN && b == -1);
        assert_eq!(a.checked_div(b).is_none(), invalid);
        assert_eq!(a.checked_rem(b).is_none(), invalid);
        if !invalid {
            let (q, r) = (a / b, a % b);
            assert_eq!(i16::from(q) * i16::from(b) + i16::from(r), i16::from(a));
            assert!(r == 0 || r.signum() == a.signum());
        }
    }
}
assert_eq!((-2i8).checked_shr(1), Some(-1));
assert_eq!(254u8.checked_shr(1), Some(127));
assert_eq!(1u8.checked_shl(8), None);
assert_eq!(u8::try_from(-1i16).ok(), None);
assert_eq!((-2i16).to_le_bytes(), [254, 255]);
assert_eq!(i16::from_be_bytes([255, 254]), -2);
```

Floating-point policy belongs to BAH-106. Defer SIMD until lane widths,
mask semantics and observable overflow are defined. Neither feature should
change the scalar rules.
