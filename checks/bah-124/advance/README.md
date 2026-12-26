# Cache certificate bytes by exact dependencies and replay on every hit

Add a process-local certificate cache using complete ordered source units, assumptions and checker identity. Check each invalidation dimension separately, compare fresh output, reject a damaged cache entry and report the failing byte after a dependency change.

Run `./dev build --offline --locked` then `checks/bah-124/advance/run` from the repository root with pinned Rust tools on PATH.

The prototype conservatively invalidates whole source units. Identity metadata is supplied by a trusted caller. The real verifier and replay kernel remain authoritative. No disk cache or skipped proof cases.
