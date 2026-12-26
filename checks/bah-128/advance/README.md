# Bind actual rustc inputs and linked executable to CLI publication

Record the Rust input, argument vector and linked executable via a forwarding compiler adapter. Compare with independently emitted source and the exact published bytes. Require a post-link adapter interruption to preserve a previously running executable and clear scratch files. The source also passes certificate replay. Assumes trusted local tools and private paths. Interruption covers the child compiler before publication, not host crashes during rename.

From the repository root run `./dev build --offline --locked` then `checks/bah-128/advance/run` with the pinned Rust tools on PATH.
