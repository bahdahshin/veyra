# Publication witness

After an offline locked debug build, run checks/bah-173/run. The adapter
compares argv and the actual temporary input with a separate emit-rust
invocation, then saves a copy of the successful native output before
publication. Failure injects an incomplete temporary output and a
nonzero exit. This case must preserve a prior destination. The fixture
uses trusted paths and stable directories, no concurrent interference,
normal process teardown and atomic rename. No crash recovery or proof
of the adapter, rustc, loader or CLI is implied. The release compiler
is built independently. Both compiler profiles share the adapter.
