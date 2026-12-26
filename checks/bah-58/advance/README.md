# Check optimized callback dispatch across the freestanding optimization matrix

Compile a callback selector at all six stable rustc optimization settings. A Rust caller checks both branch choices for every byte, including wraparound. An inverted selector must survive type checking but fail the semantic oracle. This matrix targets the installed host ABI.

From the project root run `./dev build --offline --locked` and `checks/bah-58/advance/run` with the pinned tools on PATH.
