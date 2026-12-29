# Recovery search and intake

Search log, 2026-12-29 UTC. No authenticated candidates or assigned evidence IDs.

| Source | Coverage | Remaining request |
| --- | --- | --- |
| Git | Non-shallow local history, 438 reachable commits via all refs at scan, including 216 from 88380cc. No hits from `git log --all --full-history -- build/verification/refactor/before verification/refactor-candidate`. Neither path present in the checkout. | Project custodian to search ignored files, deleted refs and former builder disks. |
| Actions | Paginated names and expiry metadata from GET /repos/bahdahshin/veyra/actions/artifacts. 202 Linux builds and 15 boot artifacts, none labeled as the original run. Sample expiries 2027-01-07 and 2027-03-28 UTC. | CI custodian to supply the original run identifier, logs and archived inputs. Contents uninspected. Expired artifacts may be absent. |
| Owner archives and backups | No original archive supplied. External backups unavailable here. | Owner to supply a read-only export and independent chain of custody if located. |

Retry on any new location or run identifier. Keep raw materials outside Git and
Linear. Assign H- plus a unique opaque code. Record acquisition and custody
separately and publish only an approved redacted index. Never execute candidates.

On a static copy, use `scripts/recover-before capture BEFORE NEW/source ORIGIN`
then `scripts/recover-before check NEW/source`. Include Cargo.lock in BEFORE.
Place toolchain, flags, compiler.o, trace and mapping beside source per BAH-141.
Add run/{target,environment,libraries,frames,state,proofs} and any related
evidence under run. Record one provenance row of five whitespace-separated
fields (ID, YYYY-MM-DD, source reference, custodian code, permission reference).
Require a second custodian to review every file against an allowlist, preserve
the following manifest outside NEW, and authenticate its SHA-256 independently.

```sh
(cd NEW && export LC_ALL=C && find . -type f -print0 | sort -z | xargs -0 sha256sum --) > inventory
sha256sum inventory
checks/bah-165/intake NEW REVIEWED_DIGEST
```

Run from a trusted checkout. Reject links, unexpected files and changed bytes.
File digests omit empty directories and permissions. Inspect provenance,
permission scope and acquisition date manually. A matching digest establishes
consistency only. Run `checks/bah-165/run` for synthetic mutation tests.
