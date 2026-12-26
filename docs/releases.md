# Release candidates

[Installation](installation.md) remains source-based. The `candidate` job
in the [Tests workflow](../.github/workflows/tests.yml) runs the launcher
and release checks on every CI run. Pull requests, manual dispatches and
pushes of `v*` tags also stage a compiler for review for 14 days with
read-only repository permissions. The job never publishes a GitHub Release
or changes a tag.

## Rebuild and inspect

Start in a clean Git checkout of the exact commit on x86-64 GNU/Linux.
Use Ubuntu 24.04 as the CI reference, with Git, Bash, GNU coreutils,
build-essential, binutils, Z3 and the minimal Rust toolchain pinned in
`rust-toolchain.toml` already available on PATH. From the root run:

```sh
scripts/check-launcher
scripts/release
```

The launcher test edits only a temporary copy. The build rejects dirty
checkouts and exports HEAD twice into fresh directories with empty homes,
independent targets and no inherited Cargo settings. It runs
`cargo build --release --locked --offline`, remaps source paths, sets the
commit timestamp as SOURCE_DATE_EPOCH, runs the release suite once and
checks both compilers against the package version and buffer example.
A byte mismatch stops staging. Existing output directories are never reused.

In the printed directory under `build/`, or the corresponding extracted
Actions artifact, run `sha256sum -c SHA256SUMS`. Check the source commit
and run URL in `provenance.txt` against the trusted Actions run. For PRs
the checkout can be a synthetic merge commit. Check the recorded Cargo.lock
and toolchain file hashes against that checkout. Restore executable permission
with `chmod +x veyra` after artifact extraction. The native backend still
requires user-managed Rust.

Compare the **veyra** digest between independent builds. Expect identical
bytes with the same source, tools, system libraries and runner image.
Runner images can change. Compare recorded Rust, Cargo, OS and linker
versions and investigate mismatches before promotion. No guarantee extends
to different hosts, metadata, archive bytes or generated user programs.
Checksums detect corruption. They provide no signature or independent
attestation of origin.

## Maintainer checklist

1. Classify each change under the [compatibility rules](conformance.md).
   Record affected revisions, targets, changed limits, proof implications
   and migration examples in the unreleased changelog. Disclose CLI, Rust
   API, ABI and toolchain changes separately. Before 1.0, label breaking
   changes explicitly and bump the minor version after a published baseline.
2. Run old and new conformance cases and explain changed outcomes. Review
   deprecations and safety corrections. Synchronize Cargo.toml, Cargo.lock,
   CLI and documentation versions. Replace the unreleased heading with
   exactly `## X.Y.Z` and record the date below it.
3. Require green minimum, pinned, cursor, tuples, arithmetic, indexing,
   representation and candidate checks. After review, tag the approved
   commit `vX.Y.Z`. Tag builds reject a mismatched version or
   unfinished heading. Verify the tag run and independently rebuild before
   announcing the source revision. Retain the run URL, manifest and hashes
   with the release record beyond CI retention.
4. For a faulty release, document the impact and last known good revision.
   Issue a new version and tag, never move an existing tag. Open the next
   unreleased changelog section and update the compatibility baseline.

## Evidence required with each candidate

The release job records Rust, Cargo, linker, Z3 and GNU objdump versions.
Cargo.lock fixes Rust dependencies. There is no external extraction
pipeline in this release. The built-in finite-v1 producer emits
`buffer.vpc` twice from independently exported sources. Both copies and
both replay transcripts must agree before staging. Each solver driver runs
again in the first clean tree, including its negative controls. The five
suite logs, replay log, certificate, input manifest, provenance and compiler
are covered by SHA256SUMS. A failing driver stops the release.

After checking the outer sums and run identity, use a separate trusted
checkout at the recorded commit. Set `artifact` to the absolute path of
the extracted candidate and run from the checkout root.

```sh
sha256sum -c "$artifact/inputs.sha256"
./veyra replay examples/buffer.vy "$artifact/buffer.vpc"
```

A successful replay establishes only the bundled example's finite claims.
The remaining logs summarize runs of their respective checkers. Rebuild
from source and rerun them to adjudicate a discrepancy. Reject missing,
stale or mismatched evidence even if a previous tag passed. Keep the
whole evidence bundle with the immutable version tag. This process neither
reconstructs the missing historical workspace nor certifies all emitted code.
