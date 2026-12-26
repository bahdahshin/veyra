# Prove x86 conditional moves implement unsigned extrema and distance

Pin complete object sections for three leaf functions and prove their register transfers for all u32 pairs. MOV loads EAX from ESI for min and max. CMP sets carry for x < y and zero for equality. For distance the second SUB computes y − x and its borrow selects the earlier x − y only when y < x. Require a counterexample for inverted carry. Assumes SysV entry, symbol offsets, preserved bytes, valid RET, GNU tools, the stated instruction decoding and local Z3. This covers the pinned x86-64 object only.

From the repository root run `./dev build --offline --locked` then `checks/bah-16/advance/run` with the pinned Rust tools on PATH.
