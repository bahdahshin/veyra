# Controlled hardware access

[BAH-99](https://linear.app/bahdahshin/issue/BAH-99) proposes a target
interface for future freestanding builds. No hardware operations are
available through the [current object ABI](../freestanding.md). Continue
to reject hardware access in pure functions and proofs, including
unreachable branches and higher-order callees.

## Platform authority

A target description identifies architecture and ABI, endianness, address
width, privilege levels, supported atomic widths, interrupt frame layouts,
barrier scopes and permitted device mappings. Reject absent capabilities
before emission. A build report must list each imported platform contract,
the operation it authorizes, required privilege and possible failures.

A platform adapter creates a unique mapping handle under an unsafe contract.
It establishes the physical range, mapped virtual range, lifetime, memory
attributes, alignment and exclusive device ownership. Use distinct types
for physical addresses, virtual addresses and byte offsets. Numeric address
equality gives no right to access memory. Restrict virtual-to-physical
translation to the owner of the active mapping. Mapping changes require
exclusive authority, platform-defined cache and translation invalidation,
and completion on all affected cores before reusing memory.

A driver receives a loan of a device handle. No integer cast, generic
pointer operation or ordinary slice conversion creates such a loan.
Unmapping consumes the handle and requires all CPU and device accesses
to have completed. Handing a buffer to a device suspends conflicting
CPU loans until completion and the required cache maintenance.

## Registers and device ordering

Each register descriptor declares offset, width, permitted read and write
operations, byte order, reserved bits and side effects. Require a checked
address calculation, containment of the entire width, natural alignment
and a matching target operation. Reject a width the target would split.
A volatile access executes exactly once whenever reached. Do not merge,
duplicate, speculate or remove it. Read-to-clear status can change on
every read. A write-one-to-clear register requires a dedicated operation
and must never use a generic read-modify-write sequence.

Volatile access alone establishes neither inter-thread synchronization
nor device completion. Use distinct compiler, CPU and device barriers.
A compiler barrier restricts code motion only. A CPU fence orders ordinary
memory in its declared scope. Device barriers order the specified classes
of device and memory transactions. The adapter must provide a completion
operation when posted writes need acknowledgment. Reject a request that
the target cannot satisfy instead of substituting a weaker barrier.

For example, prepare a descriptor in exclusive RAM, clean caches when
required, transfer the loan, issue the platform's RAM-to-device barrier
and then perform one volatile doorbell write. After observing completion,
perform the device-to-RAM barrier and any invalidation before restoring
the CPU loan. The platform contract must state what proves completion.
A timeout alone does not end device access.

## Atomic operations in ordinary RAM

Allow aligned native-width atomic objects only. All concurrent accesses to
the same location must use its atomic interface. No mixed widths or device
register atomics. Unsupported operations fail at compile time rather than
silently introducing a lock or runtime dependency.

| Operation | Permitted orders |
| --- | --- |
| Load | Relaxed, Acquire, SeqCst |
| Store | Relaxed, Release, SeqCst |
| Read-modify-write | Relaxed, Acquire, Release, AcqRel, SeqCst |
| Fence | Acquire, Release, AcqRel, SeqCst |

Require a per-location modification order. Relaxed accesses give atomicity
without publishing other memory. An acquire observing a release on the same
object synchronizes with it at a scope containing both agents. AcqRel
combines the two directions. SeqCst operations additionally participate
in one consistent total order. A failed compare-exchange is a load.
Allow Relaxed failure always, Acquire only with Acquire, AcqRel or SeqCst
success, and SeqCst only with SeqCst success. No spurious success.

## Interrupts, exceptions and privileged operations

* Use a target-generated entry and return stub. It saves required state,
  aligns the stack, supplies a typed frame and restores state on a legal
  return. Validate vector uniqueness, calling convention and stack budget.
  Handlers may not unwind, block, allocate implicitly or borrow interrupted
  locals. Declare permitted nesting and acknowledgment order.
* Interrupt masking returns an affine token containing the prior state.
  Restore in reverse order on the same core, including recoverable exits.
  Masking local interrupts does not exclude other CPUs. Shared state needs
  an interrupt-safe protocol. Reject a handler that acquires a lock its
  interrupted code may hold.
* An exception contract identifies the fault record, allowed frame changes
  and dispositions (resume, retry or terminate). Require independent
  justification for resuming at a valid instruction and for retry progress.
  Unexpected faults enter a platform termination path.
* Privileged register writes and architecture intrinsics require a
  capability for that execution level, a target-specific signature,
  declared clobbers, ordering and documented fault behavior. Forbid
  arbitrary instructions in the initial safe interface. The platform must
  establish the runtime privilege before issuing the capability.

## Executable acceptance model

Run `rustdoc --test --edition 2021 docs/proposals/hardware.md`. This
model checks mapping arithmetic and ordering choices with no device I/O.
Platform integration must additionally verify emitted access counts,
alignment, stub register preservation and barrier sequences on each target.

```rust
fn address(base: u64, length: u64, offset: u64, width: u64) -> Option<u64> {
    if !matches!(width, 1 | 2 | 4 | 8) || offset.checked_add(width)? > length {
        return None
    }
    let start = base.checked_add(offset)?;
    start.checked_add(width - 1)?;
    (start % width == 0).then_some(start)
}
assert_eq!(address(0x1000,16,12,4),Some(0x100c));
assert_eq!(address(0x1000,16,13,4),None);
assert_eq!(address(0x1001,16,0,4),None);
assert_eq!(address(0x1000,16,u64::MAX,4),None);
assert_eq!(address(u64::MAX-1,16,4,4),None);

#[derive(Clone, Copy)]
enum Order { Relaxed, Acquire, Release, AcqRel, SeqCst }
use Order::*;
fn cas_ok(success: Order, failure: Order) -> bool {
    match failure {
        Relaxed => true,
        Acquire => matches!(success, Acquire | AcqRel | SeqCst),
        SeqCst => matches!(success, SeqCst),
        Release | AcqRel => false,
    }
}
let orders = [Relaxed, Acquire, Release, AcqRel, SeqCst];
for (success, expected) in orders.into_iter().zip([1,2,1,2,3]) {
    assert_eq!(orders.iter().filter(|&&f| cas_ok(success,f)).count(),expected);
}
assert!(!cas_ok(Release,Acquire));
assert!(cas_ok(AcqRel,Acquire));
```
