# Check distribution metadata against the selected license file

Tighten the advisory Cargo preflight for simple quoted package metadata. Reject conflicting declarations, missing or empty files and paths escaping the package. Existing metadata still requires owner review. Review component coverage and third-party notices before an official release.

From the project root run `./dev build --offline --locked` and `checks/bah-71/advance/run` with the pinned tools on PATH.
