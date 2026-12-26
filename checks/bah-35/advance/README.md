# Keep the backend mode attached to emitted Rust through compilation

Bundle emitted Rust with its backend mode at the verified program boundary so run, build and object use the same mode for generation and compiler options. Exercise executable output, no_std object symbols and rejection of an output-only entry. Rustc and the linker remain trusted.

From the project root run `./dev build --offline --locked` and `checks/bah-35/advance/run` with the pinned tools on PATH.
