# Checked GPU kernels without a tensor dependency

[BAH-108](https://linear.app/bahdahshin/issue/BAH-108) specifies a future
language mode. The following text examples show proposed syntax. Neither
the Veyra 0.0.2 frontend nor the current native ABI supports GPU dispatch.
Real-device compilation and measurements belong to BAH-109 and BAH-111.

## Calling a kernel

A kernel has an explicit workgroup shape, named and typed parameters and
a unit result. A host launch supplies a three-dimensional grid of groups,
a device, a queue and arguments. Scalars are copied. Device buffers pass
descriptors containing allocation identity, element type, access mode,
offset and element count. Launch borrows the regions through completion.
A failed preflight issues no work. A successful launch returns an event.
Wait for successful completion before consuming results. On device
failure discard partial results and release loans only after quiescence.

For each axis independently, local ID ranges from zero to group size
exclusive, group ID from zero to grid size exclusive, and global ID equals
group ID times group size plus local ID. The x axis varies fastest when
flattened. Missing dimensions are one. Require nonzero dimensions,
supported group shapes, group size product and shared storage within
device limits. Check every product, byte extent and addition in a wider
host representation before narrowing to u32 IDs. For no elements, the
host returns an already completed event without launching a zero grid.
No execution order between groups is guaranteed.

## Memory and effects

| Space | Lifetime and access |
| --- | --- |
| Private | One invocation. No references escape |
| Workgroup | One group. Uninitialized until written. No cross-group access |
| Device | Explicit host-managed allocation. Shared reads or disjoint exclusive writes under the launch loans |
| Constant | Immutable for the launch. Device-visible reads only |

Require an exact address-space match. No implicit casts between host,
private, workgroup and device addresses. A load must be initialized and
in bounds. A non-atomic write must have a unique writer and no concurrent
reader. Check aliasing at launch, including overlapping subslices. Require
an injective index or a statically disjoint partition for parallel writes.
If a guard and range analysis cannot establish bounds, require a checked
access returning an explicit success or failure value. Never remove a lane
before a barrier as a response to an out-of-bounds access.

A group barrier is a rendezvous for **all** lanes in one group, including
tail lanes. Every lane executes the same sequence of barrier sites and
loop iterations around them. A barrier publishes preceding workgroup
writes to subsequent reads in the group. It gives no grid-wide ordering.
Reject lane-varying control around a barrier and calls that conceal a
nonuniform barrier. A uniform loop counter initialized from a constant
and updated identically across lanes is allowed.

Only aligned atomic u32 objects permit conflicting accesses in the
checked subset. Provide load, store, fetch-add with wrapping arithmetic
and compare-exchange. Loads permit relaxed or acquire, stores relaxed
or release. Read-modify-write permits relaxed, acquire, release or acq_rel
with no implicit default. Require an
explicit group or device scope. A failed compare-exchange permits relaxed
or acquire no stronger than success. An acquire observing a release with
mutually covering scopes publishes earlier writes. Relaxed operations
provide per-location atomicity only. Do not mix atomic and ordinary access.
Reject unsupported orders or scopes. Use separate launches and event
dependencies for cross-group phases. No spin-loop progress guarantee.

## Vector addition

The host requires three n-element views and disjoint output. Launch
`n / 64 + (if n % 64 == 0 { 0 } else { 1 })` groups for positive n.
For 130 elements this gives three groups. Only local IDs 0 and 1 in
the final group access memory. Each active lane owns a distinct index.

```text
kernel add(a: device & [u32], b: device & [u32],
           out: device &mut [u32], n: u32) -> unit group(64, 1, 1) {
    let i: u32 = global_id.x
    if i < n { out[i] = a[i] + b[i] }
}
```

## Reduction with a partial final group

Require n input elements and one distinct partial result per group.
Every lane initializes one shared slot. Tail lanes contribute zero.
Within a round, writers in the lower half read the disjoint upper half.
The barrier closes that round before the next one starts. The host may
reduce the partials in later launches with separate output storage.

```text
kernel sum(a: device & [u32], partial: device &mut [u32],
           n: u32) -> unit group(64, 1, 1) {
    workgroup scratch: [u32; 64]
    let i: u32 = global_id.x
    let lane: u32 = local_id.x
    scratch[lane] = if i < n { a[i] } else { 0u32 }
    barrier(workgroup)
    for stride: u32 in [32, 16, 8, 4, 2, 1] {
        if lane < stride { scratch[lane] += scratch[lane + stride] }
        barrier(workgroup)
    }
    if lane == 0 { partial[group_id.x] = scratch[0] }
}
```

### Required diagnostics

Point to the offending operation and include the related declaration,
guard or launch arguments. These examples specify rejection behavior.

| Invalid source or launch | Explanation and correction |
| --- | --- |
| `if lane < 32 { barrier(workgroup) }` | Divergent rendezvous. Move the barrier outside the guard |
| `out[0] = lane` by every lane | Multiple writers. Partition the range or use a supported atomic operation |
| `out[i] = a[i]` with a rounded grid and no guard | Unproved tail bound. Guard i against both lengths |
| `device_write(&scratch[0])` requiring a device pointer | Workgroup storage cannot escape. Copy a value to a device destination |
| A shared input aliases the exclusive output | Overlapping launch loans. Supply disjoint storage |

Reject unsupported pointer arithmetic and unproved synchronization in
checked kernels. Any future unsafe interface must separately document
bounds, lifetimes, synchronization, race freedom and platform assumptions.
Do not admit a launch, device read or timing result as a pure proof premise.

## Executable CPU reference

Run `rustdoc --test --edition 2021 docs/proposals/gpu-kernels.md`.
This model uses snapshots at barriers. It checks index coverage and
wrapping results across four group boundaries. It cannot test actual
device scheduling or visibility.

```rust
for n in 0..=257usize {
    let a: Vec<u32> = (0..n).map(|i| u32::MAX - i as u32).collect();
    let b: Vec<u32> = (0..n).map(|i| 2 * i as u32).collect();
    let mut out = vec![None; n];
    let mut partials = vec![];
    for group in 0..n.div_ceil(64) {
        let mut shared = [0u32; 64];
        for lane in 0..64 {
            let i = group * 64 + lane;
            if i < n {
                assert!(out[i].replace(a[i].wrapping_add(b[i])).is_none());
                shared[lane] = a[i];
            }
        }
        for stride in [32, 16, 8, 4, 2, 1] {
            let before = shared;
            for lane in 0..stride {
                shared[lane] = before[lane].wrapping_add(before[lane + stride]);
            }
        }
        partials.push(shared[0]);
    }
    for i in 0..n {
        assert_eq!(out[i], Some(((a[i] as u64 + b[i] as u64) % (1u64 << 32)) as u32));
    }
    let sums: Vec<_> = a.chunks(64).map(|chunk|
        chunk.iter().copied().fold(0u32, u32::wrapping_add)).collect();
    assert_eq!(partials, sums);
}
```
