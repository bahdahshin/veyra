# Historical build comparison is blocked

No authenticated original is available. Never infer flags from the current
build. First obtain independent provenance review under BAH-165. In two
isolated, offline environments restore the source separately with
`scripts/recover-before restore ORIGINAL/source BUILD/before`. Use reviewed
tools only. Reproduce the original target, dependencies, paths and remapping,
environment and exact command. Retain build logs, original raw objects and
the two independently generated compiler.o files. Record actual toolchain,
flags and run/{target,environment,frames,libraries} manifests in each BUILD,
with matching canonical formats and hashes of the actual linked inputs.

On an isolated analysis host with GNU binutils, run
`checks/bah-176/compare ORIGINAL REVIEWED_DIGEST A B NEW_REPORT`.
Preserve reports in private storage. Any difference blocks transfer. The tool
allows no normalization and never launches the recovered program. A matching
comparison cannot distinguish copies from independent builds or authenticate
manifest statements. Require another reviewer to repeat and sign off against
the build logs before trace work. Run `checks/bah-176/run` for synthetic ELF
and mutation controls. Synthetic copies test comparison mechanics only.
