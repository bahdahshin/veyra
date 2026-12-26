# Check explicit locals in both conditional branches

Extend the migration experiment to branch-local declarations. Match every parsed binding with a declared type, check both paths, validate proof stability and reject missing, duplicate or incorrect declarations.

Run `./dev build --offline --locked` then `checks/bah-112/advance/run` from the repository root with pinned Rust tools on PATH.

An opt-in, line-oriented prototype for scalar bindings. Only the checked lowered spelling runs in Veyra 0.0.2. General syntax changes and usability testing remain open.
