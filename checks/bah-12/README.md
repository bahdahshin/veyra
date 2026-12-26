# Check circular buffer address expressions at all lengths and u32 offsets

[BAH-12](https://linear.app/bahdahshin/issue/BAH-12) · Run `checks/bah-12/run` from the repository root.

For each legal buffer length N, compute the circular address as
((x mod N) + (y mod N)) mod N. Both inner remainders are strictly
below N so the sum is at most 510 and wrapping addition is exact.
The final index is in bounds and agrees with the mathematical sum
modulo N even if x+y would overflow a u32.

The checker emits a function for each N in both modes and checks the
ordered fragments carrying the two offsets into the checked read.
It generates 256 integer queries, one per constant divisor, covering all
u32 inputs. Local Z3 must refute each violation and find witnesses for
two wrong translations. No solver output is consumed by Veyra.

The result assumes correct translation from the checked fragments to
the stated arithmetic model, valid input buffers, and the [individual
access contract](../../docs/o7.md). Fragment matching does not validate
intervening Rust statements or establish arbitrary expression lowering.
