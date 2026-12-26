# Add a distribution readiness check pending the owner licensing decision

Document the owner decision and add an advisory local preflight for distribution metadata. This change does not select a license, grant distribution rights, modify Cargo metadata or block private builds. BAH-71 must remain open pending the owner's decision.

## Decision record for the owner

There is no root license grant in the reviewed tree. Public source visibility alone cannot establish general reuse rights. Decide separately for the compiler, standard library candidates, examples, generated support code, documentation and third-party materials.

1. Confirm who owns each component and whether prior contributors can authorize the selected terms. Record the scope of any exceptions.
2. Decide whether distribution is internal only or external. For external releases, select explicit terms with the relevant rights holders and review whether redistributing a compiled binary or generated support code needs additional notices.
3. For a standard license, record the authorized SPDX expression in Cargo metadata and include the applicable text. For custom terms use a reviewed license-file path instead. Keep notices and any required attribution with the release archive.
4. Record the approving owner, decision date, covered revisions, permitted distribution channels and review location. Recheck before publishing. If the project stays private, record that decision in the release policy instead of adding a public grant.

Run `checks/bah-71/preflight` to list the package-level metadata status. Absence returns 2. Presence still needs human review. The test runner uses temporary stand-in metadata only. No release or publication step is changed.

Run `./dev build --offline --locked` then `checks/bah-71/run` at the checkout root with the pinned Rust tools on PATH.
