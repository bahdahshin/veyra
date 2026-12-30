# Compiler and verification inputs

Git records file contents at each revision. [The inventory](inputs.txt)
records expected paths and modes so a deletion or lost executable bit
requires an explicit inventory change. Review the diff before committing.

| Maintained inputs | Purpose |
| --- | --- |
| Cargo files, toolchain pin, dev, veyra, src/ | Build and run the compiler, reference evaluator and verification code |
| specs, examples/, tests/ | Design goals, source examples, conformance cases and Rust checks |
| proofs/*.v and checks/bah-197, checks/bah-208 | [Coq replay theorems](../checks/bah-208/README.md), certificate export and independent kernel check |
| proofs/*.smt2 | Solver queries for arithmetic, tuples, indexing, representation and the cursor |
| proofs/callers.awk and proofs/*.x86_64 | Extract caller evidence and compare against reviewed instruction and relocation fixtures |
| scripts/ and .github/workflows/ | Drivers, release checks and CI entry points |

Keep compiler outputs, release bundles, raw disassembly and solver logs in
target/, build/ or temporary directories. Review changes to native fixtures
against [the cursor contract](cursor.md) before accepting a new baseline.

## Review a change

Stage intended inputs, then run `scripts/check-inputs`. For deliberate
path or mode changes, run the following from the repository root.

```sh
scripts/check-inputs --list > docs/inputs.txt
git diff -- docs/inputs.txt
git add docs/inputs.txt
scripts/check-inputs
```

The check compares the Git index with the inventory, checks for unstaged
changes to tracked inputs and rejects tracked build/ or target/ files.
It also reports untracked files under src/, proofs/, scripts/, tests/ and
verification/ locally. Scratch examples may stay untracked. CI can only
inspect files sent to GitHub. Run the check locally before pushing.

## Verification baseline

BAH-73 uses Veyra 0.0.2 at commit
`7451a99fc787f22f39969187fe60e057faca6431` as the reference for future
comparisons. This is the last merged revision before the recovery tools.
It contains the compiler, tests, proof drivers, solver inputs and native
fixtures together. The approved baseline supersedes the requirement to
recover the missing working tree for BAH-73. Historical equivalence
remains unknown.

On x86-64 GNU/Linux with full Git history, install the Rust version in the
archived rust-toolchain.toml, Z3 and GNU binutils. Run the following from the repository root.

```bash
scripts/source-snapshot baseline | tar -tf -
scripts/check-baseline
```

The first command is optional. The second exports a fresh tree, compares
the paths and SHA-256 digests of all 65 files against the
[reviewed manifest](../verification/baseline.sha256), then runs the
locked offline build, Rust tests and the archived arithmetic, indexing,
representation, tuple and cursor checks. The baseline CI job repeats
this independently of checks on the current branch. Solver and binutils
versions are reported by the cursor driver. They can vary by runner.

Use `scripts/check-baseline --list` to regenerate the inventory for
comparison. Keep the pin and manifest fixed during ordinary development.
Any replacement needs a reviewed revision, updated inventory and fresh
replay results. Passing these checks covers the archived obligations
only. Comparing a later compiler with this revision requires separate
evidence.

## Historical source

Use a full Git checkout. The initial archive contains the 0.0.1 compiler
at 551ed2c. The cursor archive contains the compiler, driver and reviewed
fixtures at 122e80e. The exporter pins full commit IDs and does not read
working tree changes. To inspect either archive, choose initial or cursor.

```bash
set -eo pipefail
dir=$(mktemp -d)
scripts/source-snapshot cursor | tar -xf - --strip-components=1 -C "$dir"
(cd "$dir" && ./dev build --offline --locked)
```

CI builds both archives. To replay the cursor check with the required
tools, run `(cd "$dir" && scripts/check-cursor)` after extracting cursor.

### Historical evidence gap

BAH-72 describes an uncommitted verification/ tree, src/arithmetic.rs,
src/publication.rs and an ignored build/verification/refactor/before/
snapshot. None of those paths appeared in the available local Git history.
The initial commit identifies the tracked files at the time of that
inventory. Its contents cannot establish the state of the modified or
untracked files. Neither archive establishes pre-refactor equivalence.

If the original workspace is recovered, preserve its source, drivers,
fixtures and snapshot under version control with their provenance.
Compare the snapshot byte for byte with any proposed reconstruction
before using it as an equivalence baseline.

### Recover a candidate from an old workspace

Use GNU/Linux and a stable, read-only copy of the old workspace. Look for
`build/verification/refactor/before/` on the original machine or in a full
filesystem backup. A Git clone omits ignored files. Preserve the original
backup separately along with its provenance, the surrounding verification
drivers and any extraction logs. No historical digest or complete list of
the files in that directory is currently available.

From the repository root, set `old` to the recovered workspace and
`origin` to a non-sensitive description of the backup, date and original
path. Capture into a fresh directory for review.

```bash
scratch=$(mktemp -d)
bundle="$scratch/candidate"
before="$old/build/verification/refactor/before"
scripts/recover-before capture "$before" "$bundle" "$origin"
scripts/recover-before check "$bundle" "$before"
```

The bundle contains the original regular files under `before/`, an
`ORIGIN` note and a sorted SHA-256 inventory. Capture rejects an empty
tree, symbolic links, special files and nested Git metadata. It does
not execute recovered code. The inventory covers relative file names
and bytes. Git does not preserve empty directories, timestamps or all
permission bits. Review file modes separately if a driver depends on them.

To test a proposed reconstruction, set `candidate` to the directory
with the same relative layout as the old before directory. The second
argument to `check` enables both inventory and recursive byte comparison.

```bash
scripts/recover-before check "$bundle" "$candidate"
scripts/recover-before restore "$bundle" "$scratch/replay"
```

Restore validates the bundle first and requires a new destination.
Use a disposable workspace for replay. Do not overwrite surviving
evidence. A successful comparison establishes equality with the supplied
copy only. A newly generated checksum cannot authenticate its own source.
Any historical claim requires independent review of origin and completeness
against contemporaneous records. Record any remaining gaps and
keep equivalence claims separate from recovery.

After reviewing provenance, contents and suitability for publication,
place the bundle at `verification/refactor-candidate/`, stage the reviewed
files and update the inventory as described above. Check that Git includes
every file, including any ignored paths, by running the check again from
a fresh checkout. CI validates a bundle at that path whenever present.
Run `scripts/check-recovery` to exercise the workflow with synthetic data.
