# Compare CLI option parsing with a bounded state machine

Enumerate every word of length zero through four over output flags, a mode switch, a value and an unknown flag. Check first-error precedence, status, complete output filename consumption and generated mode against the real CLI. Operate in a private directory with a separate source. This isolates emit-rust option handling on Linux and leaves arbitrary filesystem effects open.

From the repository root run `./dev build --offline --locked` then `checks/bah-20/advance/run` with the pinned Rust tools on PATH.
