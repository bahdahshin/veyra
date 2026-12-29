# Proofs for the two BAH-109 kernels

Use the [replay environment](../bah-208/README.md) and a fresh directory.

```sh
checks/bah-208/prove target/gpu-proof
(cd target/gpu-proof && sha256sum -c SHA256SUMS)
```

The certificate job uses the Rust frontend, Coq 8.20.1 and coqchk. No CUDA
installation is needed. The proof artifacts include the typed unit, device
text, proof sources, negative controls, revision and input hashes.

## Claims

* [Gpu.v](../../proofs/Gpu.v) proves unique output ownership, aligned and
  disjoint accesses, preservation outside the output interval (including
  all 64 guard words), and the result for every permutation of the lanes.
  Each lane evaluates its expression against the current word memory.
  The stability lemma justifies reading from the original input instead.
  Memory maps aligned relative byte addresses to word values.
* [Ptx.v](../../proofs/Ptx.v) gives a printer and symbolic executor for the
  fixed instruction subset. The same instruction lists drive both. The
  register check tracks initialization, bounds and register classes.
  Each flat lane corresponds to exactly one physical block/thread pair
  in a one-dimensional launch of 64 threads per block. The proof computes
  all 192 and 64 traces, including inactive lanes. It checks every load
  and intermediate index, and proves no lane faults. The data are symbolic.
* For vy_add the generated Device.v checks the entire LF-terminated PTX
  text against the printer, checks the typed source shape and uses the
  actual parsed operator. The compiled_add theorem relates the 131 output
  slots to Core.descend with a three-visit budget plus arbitrary spare
  fuel. The addition wraps modulo 2^32. The driver recognizer checks the
  name and argument order. GpuUnit.v checks typing independently.
* For vy_linear, [Packing.v](../../proofs/Packing.v) proves the 15
  results for a 3×2 by 2×5 product with bias and ReLU after a row-major
  gather from arbitrary strided views. The two products, their sum, bias
  addition and maximum with zero use the same operations in the same
  order as the host audit. The theorem quantifies over deterministic
  operations on word encodings. It assumes no associativity or fusion.
  Gpu.view_bound separately proves the last-element check sufficient for
  legal indices in src/tensor.rs. Packing.address_width requires an
  aligned allocation that fits the 64-bit address space.

## Trust and limits

The Rust parser, typechecker export, source recognizer, file reader,
correspondence of this PTX subset to NVIDIA semantics and the host ABI
are trusted. Review the geometry, little-endian packing, private aligned
allocation, argument order, copies and synchronization before updating
host.sha256. The digest detects drift but proves no Rust behavior.
Execution models complete lanes in arbitrary order. It does not formalize
the NVIDIA memory model, JIT, SASS, warp scheduling or device errors.

Floating-point equivalence requires matching operation semantics, including
rounding, subnormals, NaNs and signed zero. This proof does not instantiate
IEEE-754, establish finite results or validate the host tolerance. The
general CPU dense loop starts with zero and has a separate nonfinite check.
The linear fixture has no general Veyra source lowering. The result covers
these two templates only. BAH-160 and hardware validation remain open.

Controls reject a reversed source expression, a changed PTX weight offset
and a shortened lane guard. For independent physical evidence follow
[the CUDA procedure](../bah-156/README.md) and run the BAH-161 suite on
a trusted GPU host.

## BAH-157 reverse propagation

[Training.v](../../proofs/Training.v) interprets the exported conditional
from gate.vy for every incoming word and both activity flags. It proves
the two dense launches select all three gradient rows and the padded
bias row, for every output and pair of lane schedules. The unconditional
equation retains the padding products, bias additions and ReLUs. Removing
these operations requires the explicit zero identities and unchanged
ReLU results in reverse_accumulation. A control moves the second tile
from row two to row one and must fail in Coq.

This result uses the device operand order. It does not prove the host
iterator's floating-point reduction, tolerance comparison, bitwise native
ABI agreement, differentiation of arbitrary programs or convergence.
