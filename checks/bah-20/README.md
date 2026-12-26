# Exercise CLI file and process transitions on success and failure

Exercise the actual CLI on temporary files and compare status, stdout, stderr, formatting, replacement and cleanup with a small state-transition table. The table includes input paths with spaces, Unicode, an existing unrelated output and recovery from an invalid proof.

A missing source or malformed option has no publication transition. Verification failure leaves the existing output untouched. A successful build stages a new executable, renames it into place and removes private temporary state. Failed code generation leaves the previous executable usable. Checked alias rejection preserves the exact input bytes. These are process observations on the supported host. They do not prove all operating system transitions or resolve historical drop-glue extraction.

Run `./dev build --offline --locked` then `checks/bah-20/run` at the checkout root with the pinned Rust tools on PATH.
