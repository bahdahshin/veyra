# Verify CLI snapshot handoff, compiler flags and publication outcomes

[BAH-15](https://linear.app/bahdahshin/issue/BAH-15) · Run `checks/bah-15/run` from the repository root.

For both hosted build and freestanding object output, replace the
downstream compiler only inside the test process with a Rust recorder.
The recorder first edits the original disposable source, then records
the delivered Rust and arguments. Handoff must match the verified
original source even though the later file contains a false proof.
The path fixture includes spaces. Each case starts with old output.

| Outcome | Invocation | Required published bytes |
| --- | --- | --- |
| False source proof | No | Old |
| Downstream failure after writing | Yes | Old |
| Downstream success without output | Yes | Old |
| Downstream success with binary payload | Yes | Exact binary payload |

Both temporary directories and sibling staging files must be gone at
return. The test is scoped to ordinary Unix filesystem behavior and
controlled processes. It does not execute the marker artifact or establish
atomicity against other writers, crashes or real downstream correctness.
