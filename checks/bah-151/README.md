# Require a reviewed component rights record before release validation

## Owner decision

Keep distribution disabled pending a decision. This hold covers the compiler, libraries, documentation, generated code and notices. Local testing and candidate checks do not authorize distribution.

Official releases remain on hold. This internal publication policy does not restrict rights granted under the [Apache License, Version 2.0](../../LICENSE). The decision file records pending review for compiler, libraries, documentation, generated support code and notices. The owner must establish rights, exceptions and the intended scope for each component before any transition to approved.

Run `checks/bah-151/review CANDIDATE` on a trusted release host. The first gate requires a committed tab-separated record in the fixed order, with each row containing component, approved, relative tracked terms path and SHA-256. Every file must be nonempty and match its recorded bytes. The record must be independently reviewed by the owner. Hashes check consistency only. The review command checks clean inputs, Cargo metadata, candidate contents, version and offline replay. It never publishes. There was no authorized candidate to validate, so the local tests use temporary fixtures for the decision gate and check that pending status blocks validation.

Run `./dev build --offline --locked` and `checks/bah-151/run` from the repository root with the pinned tools on PATH.
