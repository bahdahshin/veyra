# Replay cached finite certificates through the CLI with build and source identity

Use `veyra check FILE --replay-cache DIR` with an existing private cache directory. The key includes the running executable bytes, finite limits, version and complete source including every transitive definition. This deliberately invalidates unrelated edits too. The key is a lookup hint only. Every hit must pass the independent kernel over the exact source and every case before reporting success. A damaged entry fails closed. Remove the identified cache file to rebuild. A cold miss runs normal verification and replay before writing a new file exclusively. Use a stable trusted cache directory and executable. Concurrent misses may require a retry.

Success reports contain a replay count and cache status. Failed claims use the existing structured proof and named binding diagnostics. Unsupported domains still fail typing. No external tactics, user axioms or solver results enter the cache. Native emission ignores this cache. Certificate generation uses memory proportional to evidence size.

Run `./dev build --offline --locked` and `checks/bah-154/run` from the repository root with the pinned tools on PATH.
