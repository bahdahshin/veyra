# Lower typed strided tensor inputs through a Veyra dense command

Use `veyra dense checks/bah-153/example.dense`. Each line contains role (x, weights, bias in order), element type, device, rows, columns, row stride, column stride and physical f32 data. Strides count elements. Bias has shape [1, output columns]. A zero stride broadcasts a read-only value. The command checks dynamic extents and allocation sizes before producing a contiguous CPU tensor. A zero inner dimension gives bias alone. Reject nonfinite inputs or intermediate results. One invocation permits 1,048,576 outputs and 16,777,216 multiply-adds.

This experimental compiler path has a separate input grammar and typed dense operation. It does not add f32 to the scalar language, accept proofs, generate native target code or dispatch to CUDA. The CLI tests compare CpuF32 outputs, padded views, empty axes, error coordinates, overflow and device and dtype mismatches.

From a clean checkout use the pinned compiler and run `./dev build --offline --locked`, then `checks/bah-153/run` from the project root.
