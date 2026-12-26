# Connect evaluator visits to higher-order branch and buffer semantics

[BAH-8](https://linear.app/bahdahshin/issue/BAH-8) · Run `checks/bah-8/run` from the repository root.

Two checked functions differ only in their final branch condition.
Both eagerly compute a selected callback into a two-byte buffer.
The selection expression costs three visits. The buffer costs eight
(one buffer, one variable, one call, callee and argument, and three
visits in the called body). Two lets bring the prefix to 13. The last
conditional and guard cost four more. The chosen arm adds three for
a read or five for a division of a read. The divisor is visited before
the zero check. The intrinsic callee name costs no visit.

The test covers all 512 inputs of each variant and every fuel value
from zero to the first sufficient one. A budget cut must stop at the
next charged visit, even if the full computation would trap. The
inverted branch exposes zero divisors and all 256 outputs of each
callback. This result applies to these expressions and their typed
environments. It leaves the general evaluator simulation open.
