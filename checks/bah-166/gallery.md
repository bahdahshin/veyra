# Gallery for discussion after the baseline

| Task | Veyra 0.0.2 | Proposed language design |
| --- | --- | --- |
| Greeting | `fn main() -> unit { print("Hello, world!\\n") }` | Same spelling |
| Mixed addition | `1 + 1.1` is unsupported | `1.0f32 + 1.1f32` with explicit conversion of the first operand in source |
| Conditional | `if x == 0u8 { 1u8 } else { x }` | Same spelling |
| Buffer | `let b = [1u8, 2u8];` | `let b: [u8; 2] = [1u8, 2u8];` |
| Finite claim | `proof same(x: u8) { x == x }` | Same spelling |
| Tensors | Separate experimental dense evaluator, outside verified programs | `let y: Tensor<f32, [2, 4], Cpu> = matmul(x, w);` |
| GPU | External prototype only | `let done: Event = launch(scale, queue, groups, upload(y, queue));` |

Which values can change? Which expressions are executable in a verified
program? Consider borrowing a buffer for a later read and requesting a
simultaneous exclusive borrow. What would you expect? What case is missing
when a result match lists only Ok? What happens to a product of [2,3] and
[2,4] matrices? Which data move in the GPU proposal? Compare that with
silently uploading a CPU value. How would you tell when work completes?
