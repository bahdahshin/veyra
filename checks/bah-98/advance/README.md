# Enforce explicit CPU and vector feature profiles on freestanding objects

Add a profile driver with baseline x86-64, v2 and bare-metal integer configurations. Validate rustc target feature output, reject unsupported combinations, and check generated code for vector registers and unapproved imports. The test exercises both hosted CPUs and the bare-metal configuration query.

An installed x86_64-unknown-none core is required for actual cross emission. Opcode inspection is a regression check for the selected fixture and does not establish general ISA safety.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-98/advance/run`.
