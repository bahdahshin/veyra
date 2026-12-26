# Check lazy callback selection and by-value byte pairs across both backends

[BAH-13](https://linear.app/bahdahshin/issue/BAH-13) · Run `checks/bah-13/run` from the repository root.

The selected callback either swaps two bytes or adds the second
to the first. On input (a,b), the function returns (b,a) or
((a+b) mod 256,a). The retained a is read **after** the call.
Each selected external callback mutates only its private copy. The
unselected callback terminates the process with a distinct failure code
if called. The freestanding trap hook is also non-returning.

Compile the emitted module and caller separately. Check all 65,536
pairs and both Boolean choices, using both generated and external
callbacks in hosted and freestanding emission. These 524,288 calls
exercise the higher-order relation by results, without relying on
function pointer address equality.

This finite check assumes the host Rust ABI and optimizer implement
the declared signatures. It excludes arbitrary callback behavior, call
multiplicity for the selected pure function, and other targets.
