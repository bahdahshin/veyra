# Train a byte model in Veyra and differentiate a dense layer on CPU

The Veyra program trains one parameter on two targets with squared loss. The batch gradient of ((w-2)^2 + (w-6)^2)/2 is 2w-8. A learning rate of 1/4 moves the initial weight 0 to 2, then 3. Each step is the exact fixed-point update (w+4)/2 rounded down on this nonnegative range. Restrict the proof of progress to the visited starting states. The harness saves the native result, reloads it as an explicit u32 value and checks inference. This example uses the current integer language.

The Rust oracle trains an f64 dense layer Y=ReLU(XW+b) with a single output. Save X, W, preactivations and residuals until backward. For the sum of squared residuals, expand the unit reduction seed to every row. Adding the two uses of each residual in its square gives 2r. Multiply by the indicator that the saved preactivation is positive (zero derivative at zero), yielding G. Then dX=GWᵀ, dW=XᵀG and db=sum_rows(G). Accumulate repeated uses by addition. Reject unsupported operators rather than silently using a zero derivative. This implementation explicitly fixes the graph and shapes. It does not differentiate arbitrary source functions.

Compare central differences at step 1e-6 with absolute tolerance 1e-7 and relative tolerance 1e-6 away from zero. The deterministic CPU regression reloads little-endian weights and requires exact same-target inference. The current compiler has no floating tensor operations or GPU dispatch, so device parity remains open.

From the repository root, run `./dev build --offline --locked` then `checks/bah-110/run` with the pinned Rust toolchain on PATH.
