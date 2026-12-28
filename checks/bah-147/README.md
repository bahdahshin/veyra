# Report evaluator branch coverage and distinguish surviving compiler mutants

Instrument the conditional dispatch in a temporary copy of the actual compiler. Compare the observed edges against a required set and use a deliberately incomplete corpus to prove that the report detects a missing edge. Compile three compiler variants and classify them by results on a fixed typed oracle. The equivalent survivor replaces nonzero by positive for unsigned u64 values. The other two must be killed. Compilation or execution failures are infrastructure failures, never counted as kills.

This report measures the two evaluator conditional edges. CI continues to run the independent BAH-58 host optimization matrix and BAH-121 diagnostic counts. It does not claim whole-compiler coverage. No new production defect was found in this corpus.

Run `./dev build --offline --locked` and `checks/bah-147/run` from the repository root with the pinned tools on PATH.
