# Verify staged compiler version and offline replay before packaging

Provide a relocation smoke test for trusted local release candidates. Run the staged binary from an unrelated directory with an empty home, check the package version and compare certificate replay output with the shipped log. The fixture tests an outdated log and a missing executable. This does not authenticate downloaded software or authorize distribution.

From the project root run `./dev build --offline --locked` and `checks/bah-66/advance/run` with the pinned tools on PATH.
