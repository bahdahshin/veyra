# Compose frontend and verifier checks for nested wrapping lets

The seed x costs one visit. A new local binding evaluates the preceding expression and adds one byte, charging a let, a binary operation, a name and a literal. By induction depth n yields x + n modulo 256 at cost 1 + 4n. For every legal depth, compare this recurrence with the typed body and evaluator. Check all x in the verifier at the exact bound and one below, then test the first invalid binding count and a scoped trap. The full sweep links an optimized Rust library with overflow checking enabled. This induction covers the specified family only.

From the repository root run `./dev build --offline --locked` then `checks/bah-126/advance/run` with the pinned Rust tools on PATH.
