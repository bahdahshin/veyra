# Test callback argument initialization and trap continuations across optimization

Link the generated object to two Rust caller builds. A pair must be fully initialized before dispatch. The two invalid indices must diverge at the checked access after two inner callbacks and before the outer one. Valid calls complete all three steps. This checks one nested signature and assumes correct C ABI lowering, without repairing historical Kani extraction.

From the repository root run `./dev build --offline --locked` then `checks/bah-21/advance/run` with the pinned Rust tools on PATH.
