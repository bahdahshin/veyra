# Reject non-Unicode arguments before CLI parsing and inventory panic assumptions

Handle non-Unicode OS arguments with a controlled CLI diagnostic before source loading. Exercise the real command boundary, retaining support for valid Unicode paths. Record remaining internal panic assumptions by phase.

## Panic review

| Boundary | Reason the operation is valid | Remaining assumption |
| --- | --- | --- |
| Command arguments | Convert each argument with into_string, propagating a diagnostic on conversion failure. Parse option values only after an arity check | The Veyra CLI is a Unicode interface. OS paths with other encodings are rejected |
| Output selection | The command validation compares required output with Option presence before the final extraction | Changes to the command table must update both branches |
| Inference result stack | Each completed subtree contributes a type. A continuation consumes exactly the arity it scheduled | Correct scheduling and early exit on type error |
| Backend type access | Program construction completes inference before emission. Detached syntax cannot authorize generation | Complete annotation of every emitted node |
| Evaluator lookups | Typechecking resolves globals, local bindings and function shapes. Fresh call environments align parameters with arguments | The low-level evaluator API requires matching typed declarations and bindings |
| Allocation and recursion | Parser, evaluator and case limits reject work beyond their bounds | Host memory failure, stack exhaustion outside the tested paths and external tool failures can still terminate execution |

This change narrows a CLI failure mode. The table records preconditions for follow-up proof work and is not a universal panic-freedom guarantee.

Run `./dev build --offline --locked` then `checks/bah-41/run` at the checkout root with the pinned Rust tools on PATH.
