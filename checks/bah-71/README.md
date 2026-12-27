# Review package licensing before a project release

The [Apache License, Version 2.0](../../LICENSE) covers Veyra. Cargo declares
`Apache-2.0` and disables registry publication. The preflight checks metadata
only. The [release review](../bah-151/README.md) remains pending.

## Owner review checklist

1. Confirm who owns each component and whether prior contributors can authorize the selected terms. Record the scope of any exceptions.
2. Decide whether distribution is internal only or external. For external releases, select explicit terms with the relevant rights holders and review whether redistributing a compiled binary or generated support code needs additional notices.
3. For a standard license, record the authorized SPDX expression in Cargo metadata and include the applicable text. For custom terms use a reviewed license-file path instead. Keep notices and any required attribution with the release archive.
4. Record the approving owner, decision date, covered revisions, permitted distribution channels and review location. Recheck before publishing. If the project stays private, record that decision in the release policy instead of adding a public grant.

Run `checks/bah-71/preflight` to list the package-level metadata status. Absence returns 2. Presence still needs human review. The test runner uses temporary stand-in metadata only. No release or publication step is changed.

Run `./dev build --offline --locked` then `checks/bah-71/run` at the checkout root with the pinned Rust tools on PATH.
