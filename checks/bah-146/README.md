# Exercise CLI limits and failed publication against retained artifacts

Generate inputs below, at and above the parser limits for let bindings, chain length, nested groups, and buffer widths. Check complete proof products of 32,768, 65,536 and 131,072 inputs. For denied inputs preserve a prior output, require a specific diagnostic and reject any partial success. Exercise destination-directory collision and a read-only filesystem. The existing BAH-57 interruption and BAH-122 process limit checks remain in CI.

Trust the local compiler and filesystem. Neither the 768-level internal traversal limit nor the million-step budget is a process-wide bound. The supervisor limits a single request. Operators must limit concurrent children and aggregate storage. Infallible allocation, stack exhaustion and host crash timing remain outside these fixtures.

Run `./dev build --offline --locked` and `checks/bah-146/run` from the repository root with the pinned tools on PATH.
