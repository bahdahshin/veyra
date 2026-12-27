# Replay parser exits after independent token coordinate reconstruction

For any lexically accepted file, re-locate each token by independently skipping whitespace and comments, check its byte range and Unicode coordinates, then replay parsing after inserting UTF-8 line comments at every boundary. Check full tree identity or identical diagnostic after restoring coordinates. Exercise the last valid and first invalid nesting, binding and operation counts, nested argument lists and recursion rejection. This establishes a layout invariant on the replayed streams. The lexer supplies token spellings and the parser is shared, so general grammar equivalence remains open.

Run `./dev build --offline --locked` followed by `checks/bah-132/run` from the repository root with the pinned tools on PATH.
