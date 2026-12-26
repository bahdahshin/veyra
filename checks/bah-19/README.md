# Check lexer comment continuation against a byte-state translation

Model the lexer's whitespace and comment loop as explicit byte transitions. Replace the string-pattern operation in the model with safe byte slice matching and compare the stop position against the actual lexer through parse diagnostics.

The two ASCII slash bytes encode exactly the UTF-8 pattern. Prefix recognition is equivalent at a scalar boundary. In a comment, bytes are skipped until LF or end without forming an intermediate string slice. The next examined byte is at a boundary because LF cannot be a continuation byte. Each step advances the byte offset, so the remaining byte count decreases. The outer continue resumes at the first non-comment byte, preserving the original line and column counters.

The model checks every Unicode scalar as a comment payload and exercises the compiler over combinations of several boundary strings. This validates the skip path. It does not replace an extraction proof for all Rust control flow, pattern traits or backend recursion.

Run `./dev build --offline --locked` then `checks/bah-19/run` at the checkout root with the pinned Rust tools on PATH.
