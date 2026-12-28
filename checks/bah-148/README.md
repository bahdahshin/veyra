# Import verified byte-partition lemmas through a source-bound module interface

A Rust module exports only a checked import backed by the exact Veyra statement, assumptions and implementation. Replay the module certificate before composing its functions with a caller. The caller proves its own obligations again, over all 65,536 index and split combinations. A modified assumption invalidates the module certificate. The negative callers break progress, partition disjointness or divisor safety and must fail verification.

The length is 255 bytes. An active index is strictly below 255, so successor and remaining distance are representable even under byte wrapping. The predicate establishes exactly one logical writer and a strictly decreasing rank. It assumes a single writer respects that predicate. This experiment uses a Rust import boundary with the existing whole-source verifier. It does not add Veyra import syntax, unchecked theorem application or physical pointer permissions.

Run `./dev build --offline --locked` and `checks/bah-148/run` from the repository root with the pinned tools on PATH.
