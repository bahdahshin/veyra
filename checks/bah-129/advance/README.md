# Replay borrowed byte iteration through normal, error and unwind exits

Translate borrowed byte iteration to an index machine with visit, error, unwind, release and drop events. A successful step consumes one initialized byte. A failing callback emits no later visits. Compare traces over every position, including EOF, using both lexer-like slash and CLI-like option payloads. Assume a live immutable allocation, valid borrowing, ordered iteration and unwinding Rust with nonpanicking destructors. The trap is a modeled error return. A process abort would skip cleanup. This is a local model and leaves extraction of the full original paths open.

From the repository root run `./dev build --offline --locked` then `checks/bah-129/advance/run` with the pinned Rust tools on PATH.
