# Preserve failing frontend phase and source sites without diagnostic reprocessing

Run parsing, annotation and verification once in Program::load_with_diagnostics. Render errors against the exact definitions at failure. Route both the ordinary loader and JSON checker through the same implementation. This preserves token locations for frontend errors. Optimized PC mapping and general error recovery remain open.

From the project root run `./dev build --offline --locked` and `checks/bah-119/advance/run` with the pinned tools on PATH.
