# Validate each emitted unchecked read against its typed bound and allocated names

Compute a preorder allocation schedule on typed syntax and derive the exact suffix required for each unchecked read, including the index, immutable buffer, source coordinates, width and diverging trap. Check all declared temporaries against the independent count. Exercise every width in both emission modes, compile the result, reject a substituted bound or index and rerun the callback ordering controls. This checks syntactic dominance for the current Rust templates. Full expression semantics and downstream Rust validity remain assumed.

Run `./dev build --offline --locked` followed by `checks/bah-134/run` from the repository root with the pinned tools on PATH.
