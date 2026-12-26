# Add a repeatable diagnostic repair benchmark for developers and models

Supply broken programs, expected diagnostic locations and runnable repairs. Score independent submissions against reference output and replayed proof obligations.

Run `./dev build --offline --locked` then `checks/bah-47/advance/run` from the repository root with pinned Rust tools on PATH.

Give only the three .vy files and the language reference to each participant. Ask them to retain the result types, return one for type and 42 for the other two, and add a proof for double(21). Save each repair under its stem with extension .fixed. Set REPAIRS to the directory path. Record attempts before exposing reference repairs.

This tests the harness and reference repairs. Model accuracy needs independent attempts. Output checks assume trusted submissions and do not measure semantic equivalence beyond the supplied cases.
