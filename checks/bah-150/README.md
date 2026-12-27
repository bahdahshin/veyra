# Measure freestanding callback stack high water on a private stack

Call the real emitted apply function on a 64 KiB private stack and record the deepest changed byte across return addresses, alignment, the indirect callback and a nested helper. Reject unapproved imports and detect a deliberately enlarged callback frame against the small-frame baseline. Each frame reserves its alignment slot explicitly. Recheck all 256 inputs in three separate process runs at optimization levels s, 2 and 3. The unoptimized object imports a panic helper with unknown stack cost and is excluded from this profile.

This is a touched-byte high-water measurement for a fixed SysV AMD64 call graph. Untouched reservations, writes matching the fill byte, arbitrary callbacks, abort paths, deeper helpers and interrupts have unknown bounds. The entry switch assumes the inspected call chain fits in the supplied stack. No red zone or unwinding is permitted.

Run `./dev build --offline --locked` and `checks/bah-150/run` from the repository root with the pinned toolchain on PATH.
