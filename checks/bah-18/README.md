# Check cleanup across collection construction and unwind boundaries

Instrument the ownership transfer from a vector of boxed values into a BTreeMap and check exactly-once destruction on successful return, error propagation and Rust unwinding. Also check duplicate-key replacement and fallible capacity reservation.

## Argument and scope

The initialization frontier partitions constructed values into those still held by the consuming iterator, the current local and those moved into the map. Each transition consumes exactly one source and initializes one destination. Replacement moves the old value out, which the statement then drops. At exit the owning locals and the iterator exhaust that partition. The test records identities without assuming destruction order. Every injected exit is checked against a separate multiset oracle. A missing destructor leaves a zero count and duplicate cleanup increments it twice.

This checks the pinned Rust implementation on finite traces with unwind enabled. Capacity overflow is a deterministic reservation error, not a simulated process OOM. Abort, destructor panics, allocation failure inside an infallible collection and general Rust drop glue remain outside this evidence.

Run `./dev build --offline --locked` then `checks/bah-18/run` at the checkout root with the pinned Rust tools on PATH.
