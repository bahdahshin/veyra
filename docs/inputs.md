# Compiler and verification inputs

Git records file contents at each revision. [The inventory](inputs.txt)
records expected paths and modes so a deletion or lost executable bit
requires an explicit inventory change. Review the diff before committing.

| Maintained inputs | Purpose |
| --- | --- |
| Cargo files, toolchain pin, dev, veyra, src/ | Build and run the compiler, reference evaluator and verification code |
| specs, examples/, tests/ | Design goals, source examples, conformance cases and Rust checks |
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

### Missing evidence for BAH-73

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
