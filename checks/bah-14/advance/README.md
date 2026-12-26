# Verify exact print serialization and hosted write failure behavior

Encode all ASCII scalars and selected Unicode width boundaries as JSON escapes. Compare output as raw UTF-8, check proof erasure at the generated source boundary, and use Linux /dev/full to exercise the failing write path. Limited to the installed hosted runtime and this payload.

From the repository root run `./dev build --offline --locked` then `checks/bah-14/advance/run` with the pinned Rust tools on PATH.
