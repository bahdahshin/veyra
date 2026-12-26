# Recover independent syntax errors at declaration boundaries

Add a diagnostic-only runner for files with one declaration per line. Use the production parser, preserve original line and byte-column positions across CRLF and UTF-8 comments and report errors on both sides of a valid declaration. Valid multiline programs bypass recovery. For malformed multiline input this line-based mode may produce secondary errors. It never authorizes compilation. Optimized machine address mapping is still open.

From the project root run `./dev build --offline --locked` and `checks/bah-37/advance/run` with the pinned tools on PATH.
