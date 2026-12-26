# Check returned callback identity and argument order at the ABI boundary

Return either of two externally supplied transformations from a generated function, then call the returned pointer twice. Require exact ordered arguments and return bytes for both choices and all 256 inputs. Atomic counters are test instrumentation in a single-threaded caller. This covers a specific C ABI signature.

From the repository root run `./dev build --offline --locked` then `checks/bah-13/advance/run` with the pinned Rust tools on PATH.
