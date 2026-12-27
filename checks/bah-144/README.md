# Score independent first attempts at three diagnostic repairs

One Codex session attempted the three BAH-47 tasks without reading reference fixes. The model saw the invalid files, the Veyra 0.0.2 guide, JSON diagnostics and the benchmark scoring script including expected outputs. This is an open-book baseline with known output targets. The session had previously worked on Veyra. It does not measure untrained users or general model accuracy.

Protocol v1 asks for a minimal runnable repair that preserves the intended operation. For the missing double function add an exhaustive byte-input property. Keep the first submitted source in each case, then compile, run and replay separately. The type and block tasks have no proof obligation. The name task requires the named proof and 256 cases. Failure categories are compile, runtime, wrong output, missing proof and replay. Use only trusted local submissions.

The frozen repairs passed all three builds and output comparisons and the one required replay. The scorer also checks deliberate failures. Reproduce scores with the included files. Exact model sampling parameters were unavailable.

Run `./dev build --offline --locked` and `checks/bah-144/run` from the repository root with the pinned tools on PATH.
