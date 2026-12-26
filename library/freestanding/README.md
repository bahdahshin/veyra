# Freestanding reservation API

The Veyra 0.0.2 [arena](arena.vy) computes offsets without pointers, heap
allocation, mutable global state or references. The platform owns an
exclusive region of capacity bytes with a four-byte-aligned base. Start
with cursor zero. Call `arena_reserve(cursor, size, capacity)`.

* Zero means failure. Leave the old cursor unchanged. The call rejects
  empty requests, invalid cursors and insufficient room for padding or data.
* A nonzero end reserves the half-open byte interval [end − size, end).
  Replace the cursor with end before reserving again. The start is a
  multiple of four. Only move the cursor backwards after the corresponding
  region is no longer in use.

The first subtraction is guarded by cursor ≤ capacity. Checking the
padding against that difference makes the aligned start representable.
The final size check proves that adding size cannot wrap. Veyra checks
all four initial alignment classes for a three-byte request and specific
u32 boundaries. These finite claims alone do not establish all u32 cases.

The caller supplies storage, enforces lifetimes and serializes access.
No synchronization or hardware access primitive is implied. The [sample
startup](start.rs) uses a Linux x86-64 loader, a platform stack and a
non-returning trap hook. Replace these for another platform. See the
[embedding contract](../../docs/freestanding.md).

```sh
./veyra object library/freestanding/arena.vy -o arena.o
./dev test --offline --test freestanding
```

On Linux x86-64 the test links a static executable with no standard library
and compares native calls with widened arithmetic for every combination
of capacity 0–32, cursor 0–33 and request 0–33. It exercises offsets only
and makes no bare-metal startup or kernel-readiness claim.
