# Check precedence and AST structure across every binary operator triple

[BAH-6](https://linear.app/bahdahshin/issue/BAH-6) · Run `checks/bah-6/run` from the repository root.

This check asks the real parser for the complete trees of all 13³
unparenthesized three-operator strips on four different identifiers.
A Unicode comment followed by CRLF precedes each strip. The oracle
checks operand order and every operator spelling and source coordinate.
Each strip also has an invalid twin with the last operand missing.

For a nonempty strip, precedence makes the least binding tier the root
tier. Within that tier, left association makes the last occurrence the
root. Both sub-strips are shorter, so recursion ends at the prescribed
identifier. This characterizes the tree without using the parser's
precedence-climbing algorithm. Parsing is intentionally separate from
typing these expressions. This is a finite syntax check. Parentheses,
arbitrary chains and full-source lexer refinement require further work.
