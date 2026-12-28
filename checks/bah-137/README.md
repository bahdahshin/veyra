# Replay original lexer and CLI MIR edges with an explicit call inventory

Export the tracked original revision, emit Rust MIR twice and check deterministic control-flow reports for lex, same_file, compile and run. Validate successor existence and cleanup destinations, distinguish returns, unreachable and unwinding exits, and report the operations whose semantics remain assumed. Compare original and current executable observations on accepted, malformed and aliasing inputs. Rustc and library contracts remain trusted. This checks the graph and selected behavior, not a formal semantics of all MIR operations. Requires full Git history.

Run `./dev build --offline --locked` followed by `checks/bah-137/run` from the repository root with the pinned tools on PATH.
