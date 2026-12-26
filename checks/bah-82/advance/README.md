# Implement and prove inverse operations on little-endian byte pairs

Increment and decrement byte pairs with explicit widths, carry handling and no heap dependency. Prove all byte pairs round-trip under wrapping addition and compile hosted and freestanding versions.

Run `./dev build --offline --locked` then `checks/bah-82/advance/run` from the repository root with pinned Rust tools on PATH.

This is a value-level interface. Borrow checking, alignment of external storage and a stable wire ABI remain separate work.
