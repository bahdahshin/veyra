# Check first failure ordering for competing false and trapping tuples

Exhaust all 256 pairs of false and trapping ranks in a four-Boolean product. Compare verifier diagnostics with big-endian tuple order and require an earlier successful declaration to clear bindings and fuel. Ties favor the explicit trap branch. Larger binder lists and arbitrary proof expressions remain open.

From the repository root run `./dev build --offline --locked` then `checks/bah-9/advance/run` with the pinned Rust tools on PATH.
