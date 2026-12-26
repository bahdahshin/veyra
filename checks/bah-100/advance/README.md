# Validate the ELF loader contract and reject malformed bare-metal images

Read little-endian ELF64 program headers directly. Require two page-aligned identity mappings, a file-backed entry, a writable non-executable zero-fill region for the stack, and bounded segment extents. Reject mutated entry, permissions, physical address and stack size.

The loader validator covers this specific image format. It does not boot the image or infer runtime memory ownership.

From the project root with the pinned Rust tools on PATH, run `./dev build --locked --offline` and `checks/bah-100/advance/run`.
