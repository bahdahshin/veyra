# Validate generated callback dispatch and a nonreturning trap boundary

Compile an emitted freestanding object with a separately compiled Rust caller. Pass a typed external function pointer, observe its exact arguments and invocation count, and use a nonreturning trap implementation to distinguish divergence from normal return.

The first argument to the generated division is evaluated before the second. Consequently the callback has run exactly once when the zero divisor transfers control to the trap handler. A separate process records the exit code. A second callback would change the counter. Normal return on zero is rejected. All nonzero byte inputs exercise the same ABI on the success path.

This is an execution-based alternative for one function-pointer shape and one diverging operation. It assumes compatible C ABI and a correct linker. It does not repair the original Kani extraction or establish all generated functions.

Run `./dev build --offline --locked` then `checks/bah-21/run` at the checkout root with the pinned Rust tools on PATH.
