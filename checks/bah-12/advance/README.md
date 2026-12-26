# Check wrapping affine indices under conditional length reduction

For every supported length, show that u32 wrapping multiply and add followed by a conditional choice between the unchanged index and its remainder yields an index below the array length. Replay with Z3 and force a counterexample when the comparison is weakened. Match the checked access in emitted freestanding Rust. The algebra assumes unsigned semantics and a faithful translation of the named index expression.

From the repository root run `./dev build --offline --locked` then `checks/bah-12/advance/run` with the pinned Rust tools on PATH.
