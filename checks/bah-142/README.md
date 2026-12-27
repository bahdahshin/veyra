# Recover multiline declarations and trace optimized division back to source

Parse whole inputs before attempting recovery. On failure, resynchronize at declaration lines with a named function or proof and translate byte locations back to the original file. Test two independent errors with CRLF and UTF-8 comments. This diagnostic-only scanner assumes named declarations begin on fresh lines and can produce secondary diagnostics after malformed strings.

For the division fixture follow the operator token through the emitted trap coordinates and use the optimized divide instruction and DWARF line table to recover the generated Rust line. Check the hosted failure at the same source location. This demonstrates a single x86-64 operation. It leaves general instruction ranges and expression attribution open.

Run `./dev build --offline --locked` and `checks/bah-142/run` from the repository root with the pinned tools on PATH.
