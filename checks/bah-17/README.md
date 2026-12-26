# Model live byte ranges and allocation identity across resize

Give buffer accesses an explicit allocation identity, initialized prefix and permission. Check preservation and invalidation for failed, moving and in-place reallocations, including a negative control where the same numeric address incorrectly authorizes a stale access.

## Interpretation

For the byte-prefix subset, a place is (generation, offset, length). A pointer cast that preserves the allocation carries the generation and offset through unchanged. An integer address alone supplies no generation. Read access requires a matching live generation and a range contained in the initialized prefix. A unique loan excludes owner accesses until the loan ends. Model freeze and replacement as distinct operations. Allocation failure preserves the whole old state.

On success choose a fresh generation, even for address reuse. The new initialized prefix is the minimum of the old prefix and new extent. For each retained offset i the new byte equals the old byte at i. These three facts imply the stale-pointer and retained-prefix results by substitution. A consuming transition requires exclusive access. A loan cannot span resize. Deallocation removes the generation entirely.

The executable finite model exercises extents through eight bytes and contrasts the state transitions with a live Vec. Its numerical addresses are model labels. It does not derive Rust aliasing rules, provenance or allocator contracts from machine instructions.

Run `./dev build --offline --locked` then `checks/bah-17/run` at the checkout root with the pinned Rust tools on PATH.
