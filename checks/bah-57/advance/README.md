# Test atomic publication after an interrupted compiler and alias rejection

Simulate an interrupted downstream compiler that leaves a partial object. Assert preservation of a previous destination, scratch cleanup and hard-link rejection with whitespace and Unicode paths. This does not simulate a machine crash or allocator failure.

From the project root run `./dev build --offline --locked` and `checks/bah-57/advance/run` with the pinned tools on PATH.
