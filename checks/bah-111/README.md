# Prove tensor offsets and GPU write coverage with CPU benchmark controls

## Proof obligations

The first Z3 query models dynamic extents and byte offsets as mathematical integers. For a valid positive-width matrix with leading dimension at least its column count, an allocation of rows × pitch × 4 bytes fits a signed 64-bit address displacement. The final byte of any valid element lies before the end. This conservative rule requires padding through the end of the final row. A second model considers 64-lane groups and every length from 1 through 2³²−1. Every live output has exactly one lane, and a guard suppresses writes to tail elements. Empty inputs issue no dispatch. Removing the pitch and tail restrictions yields concrete counterexamples. The runner compares the entire proof transcript and rejects unknown or timed-out results.

These proofs assume checked host shape arithmetic, a live allocation supporting the complete range, nonoverlapping writable views, correctly lowered IDs, unique hardware invocation, correct device synchronization and a trusted driver. No unchecked device access or GPU performance claim follows from the mathematical model alone.

## Reproducible CPU control

The binary compares scalar row-major loops with an LLVM-optimized transposed-right-hand-side baseline built using rustc -O. It measures a bias-free f32 matmul, a full reduction, and one SGD step on squared loss with one trainable scalar gain. The training step includes the forward product, reduction of the gradient and gain update. The two exact implementations are a regression control rather than vendor GEMM. The matrix size is odd. Compare every prediction, the reduction and the updated weight including a gradient check. Reject NaN and infinity even if both implementations produce the same bit pattern. Tolerances are absolute 1e-5 and relative 1e-5.

Run `checks/bah-111/benchmark` separately on an idle x86-64 Linux machine. Record compiler and CPU, warm up twice, collect seven synchronized elapsed batches, and report medians. CPU transfer cost is zero, transpose preparation is reported separately and the peak is process RSS in KiB. Do not gate CI on noisy shared-worker speed. Use a fresh deployment-specific baseline after toolchain or hardware changes. Review a repeated median exceeding the stored median by the greater of 10% or three median absolute deviations on two independent runs.

The sibling BAH-109 hardware runner can be enabled by setting GPU_REQUIRED=1 in a combined checkout. It fails when unavailable. The ordinary CPU check reports a distinct hardware skip. Device timings, GPU gradients, actual device memory peaks, published repeated hardware thresholds and provisioned runner integration remain open.

From the repository root, run `./dev build --offline --locked` then `checks/bah-111/run` with the pinned Rust toolchain on PATH.
