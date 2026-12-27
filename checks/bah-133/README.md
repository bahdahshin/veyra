# Exhaust the staged publication transition graph including failed cleanup

Explore all reachable publication states with explicit stage ownership and Windows sharing retries. Prove the prior destination survives every failure by closure under successors. Check the same invariants against the actual publish function including absent input, collision, failed rename and replacement. Assumes stable disjoint paths, exclusive stage creation and atomic rename. Untrusted concurrent mutation, crashes, alias resolution and general CLI adapter refinement remain outside the model.

Run `./dev build --offline --locked` followed by `checks/bah-133/run` from the repository root with the pinned tools on PATH.
