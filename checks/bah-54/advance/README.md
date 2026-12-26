# Reject stale evidence across all artifact-producing CLI paths

Exercise the CLI with a successful proof followed by a failing claim, both with and without an existing artifact. Check stdout, preserved bytes and downstream compiler isolation, then replay a valid certificate against changed input. Covers ordinary local failures.

From the project root run `./dev build --offline --locked` and `checks/bah-54/advance/run` with the pinned tools on PATH.
