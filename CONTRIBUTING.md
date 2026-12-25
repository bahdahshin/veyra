# Contributing to Veyra

Start with the [development instructions](AGENTS.md) and the
[versioned guide](docs/guide.md). Work from an up-to-date main branch
and keep each pull request focused on one reviewable change.

## Prepare a change

1. Describe the problem with a minimal example, expected behavior and
   actual result. Record the source revision, compiler version and host.
   For a design proposal, describe the decision and trade-offs.
2. Consult the [conformance policy](docs/conformance.md) before changing
   language behavior. Add a regression test that distinguishes the old
   and intended results. Include boundary and rejection cases. For a
   proof change, include a false claim and a trap or limit case. Keep
   full finite domains and the distinction between failure and exhaustion.
3. Update the affected rule and its guide together. Keep proposed features
   clearly separate from supported syntax. Stage intended inputs and
   review [inventory changes](docs/inputs.md) before committing.
4. Run the following checks at the repository root.

```sh
git diff --cached --check
scripts/check-inputs
./dev build --offline --locked
./dev test --offline --locked --no-fail-fast
```

Use the [CI table](README.md#continuous-integration) to select additional
checks for proof drivers, the archived baseline and release tooling.
Include both hosted and freestanding coverage for backend changes.

## Design proposals

Place decisions under `docs/proposals/` and record the issue, assumptions,
alternatives, examples, failure modes, open questions and implementation
status. Link to the rules that would change. Mark illustrative Veyra syntax
with a text fence. For executable Rust models use fenced Rust with
assertions. State exactly what each model demonstrates and which guarantees
still need implementation or proof. Keep the models self-contained.

Run the same check as the pinned toolchain CI job with Rust on PATH.

```sh
set -e
for proposal in docs/proposals/*.md; do
    [ -f "$proposal" ] || continue
    rustdoc --test --edition 2021 "$proposal"
done
```

Inspect the test count when adding an executable model. Reviewers should
check that the model exercises the actual decision, including at least
one boundary or invalid case. A passing model alone does not establish
compiler support.

## Review and maintain the reference

- **Author** — Link the issue and list the scope, changed files of interest,
  compatibility impact, proof assumptions, test results and remaining gaps.
  Mention any checks that could not run.
- **Reviewer** — Reproduce the principal example and one failure case.
  Check type and effect rules, trap behavior, artifact publication and
  relevant ABI or safety obligations. Resolve conflicts between examples
  and normative rules explicitly. Request changes for weakened proof
  domains or unsupported verification claims.
- **Maintainer** — Confirm required CI results apply to the latest commit,
  resolve review findings and record any deferred work before merging.
  For version changes, synchronize Cargo metadata, CLI, README, language
  reference, guide, proof examples and integration notes. Run the guide
  from a fresh checkout and verify expected outputs and links. Record
  changes and migrations in the [changelog](CHANGELOG.md). Follow the
  [release checklist](docs/releases.md) and retain each published revision
  through its immutable release tag.
