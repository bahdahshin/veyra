# Train a seeded dense layer with a compiled Veyra reverse gate

Compile and link Veyra's active-lane rule into a no-dependency Rust trainer. Minimize half the squared norm of a [3,5] ReLU output. Save the activation once and use it for both loss and reverse propagation. The Veyra function returns the incoming gradient bits for positive finite activations and zero at zero. Gradients of shared weights and broadcast bias accumulate over samples. The input is constant. CPU checks cover an analytic fixture, inactive lanes and central differences with epsilon 0.001 and relative error bounded by 0.01 times max(1, absolute gradient).

GPU_REQUIRED=1 runs the same training and reload on CUDA. The reverse product stacks the bias reduction row under the transposed input and accumulates two tiled calls to the existing GPU kernel. This reuse is valid only because features and upstream gradients are nonnegative. Reject unsupported signs. Compare finite results at 1e-5 absolute plus 1e-5 relative tolerance. The fixed trainer is not a general Veyra AD transform. Local execution covered CPU training and CUDA object compilation. Device parity remains unobserved.

From a clean checkout use the pinned compiler and run `./dev build --offline --locked`, then `checks/bah-157/run` from the project root.

The check-local model format starts with ASCII `VY157 f32le 2x5+5` and LF,
then ten row-major weight values and five bias values as little-endian f32.
Negative finite model parameters are supported. Features and incoming
activation gradients must be nonnegative for the tiled reverse product.
Each reload is a new process. The mandatory run crosses both saved models
with both execution modes, independently regenerating an eight-step CPU
reference in each process. CUDA_VISIBLE_DEVICES in the hardware job pins
all processes to the same UUID. The initial positive parameters keep the
central differences away from zero. A separate zero fixture tests the kink.
