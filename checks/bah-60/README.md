# Create private compiler scratch directories and document executable selection

Create Unix scratch directories with an owner-only mode at creation. Apply staged file permissions to the held file descriptor. Test the actual compiler invocation under a permissive umask, with explicit compiler selection, failures and cleanup.

## Trust boundaries

The compiler uses VEYRA_RUSTC when supplied and otherwise resolves rustc through the invoking environment. Treat both PATH and overrides as trusted configuration. A controlled build should use a pinned absolute executable, a trusted working directory, a private temporary root and a restricted PATH including the intended linker. Do not use compiler selection from untrusted source metadata.

Creation is exclusive. An existing name makes creation fail and is never adopted. The owner-only mode may be further restricted by the caller's umask. On non-Unix hosts security still depends on inherited private directory permissions. Drop attempts recursive cleanup. Termination, IO errors and externally removed entries can prevent cleanup.

The output stage uses create_new. Apply permissions through the same open handle before rename. The output directory must be trusted and remain stable throughout checking, staging and publication. Alias checks and rename are separate operations. A hostile writer in that directory or a same-user interferer is outside the guarantee. Generated Rust text output follows a separate ordinary write path.

Run `./dev build --offline --locked` then `checks/bah-60/run` at the checkout root with the pinned Rust tools on PATH.
