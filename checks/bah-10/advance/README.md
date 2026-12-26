# Round-trip every legal buffer width across a real object boundary

Generate separate Rust callers and Veyra identity functions for lengths 1 through 256. For each by-value transfer, compare every byte after wrapping more than one distinct seed, require the expected size and alignment, and keep the caller copy intact. This targets the installed Linux ABI, not arbitrary nested types.

From the repository root run `./dev build --offline --locked` then `checks/bah-10/advance/run` with the pinned Rust tools on PATH.
