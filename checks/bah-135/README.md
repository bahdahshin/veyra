# Compare the recursive proof visitor with a complete rank-based evaluator

For any input accepted by annotation, decode the binder product into a fresh environment in rank order. Compare success counts, first failing assignments and diagnostics with the recursive visitor under the same fuel budget. Cover callbacks, strict and skipped reads, misplaced binders, later failing declarations and all domain sizes up to the case cap. The visitor argument assumes the same typed evaluator and complete finite domains. General type soundness and evaluator refinement remain separate.

Run `./dev build --offline --locked` followed by `checks/bah-135/run` from the repository root with the pinned tools on PATH.
