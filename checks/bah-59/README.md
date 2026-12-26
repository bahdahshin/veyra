# Bound local verification resource use with a supervised check mode

Add a GNU/Linux verification wrapper with a byte admission limit, a wall timeout, a CPU limit and a virtual-memory limit. It accepts only a source stream on stdin, invokes the pinned local checker and forwards a success report only after successful completion. Add rejection tests for oversized input and failed claims.

## Operating assumptions

Use the prebuilt target/debug/veyra from a trusted checkout. The runner reads at most 262145 bytes and rejects more than 256 KiB. Apply a ten CPU second and 512 MiB virtual-memory ceiling to the child, including its worker stack. Bound input acquisition and verification independently to 15 seconds. Cap each output file at 1 MiB, disable core files, and use a private temporary directory. All rejection, timeout, allocation failure and signal paths are inconclusive unless a valid counterexample was independently obtained. No partial stdout is accepted on failure. The compiler's existing per-case fuel and depth checks still apply.

These are deployment defaults for local use. A source stream can make work grow with its number of declarations and finite case products. Limit concurrency outside this process and monitor cumulative storage. This wrapper is not an OS sandbox. It assumes trusted tools, a trusted working directory, an ordinary filesystem, a trusted temporary root and GNU utilities. It does not confine native programs or authorize a public compilation service.

Run `./dev build --offline --locked` then `checks/bah-59/run` at the checkout root with the pinned Rust tools on PATH.
