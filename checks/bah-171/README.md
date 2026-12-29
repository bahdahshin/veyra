# Token vector ownership in lex

Extract the current unoptimized MIR using rustc 1.100.1. Start bb0 with
no vector. Vec::new establishes ownership only on its normal edge.
Reborrowing and push require ownership and preserve it on both edges.
Moving the result discharges the local obligation by transfer. Drop
consumes ownership even on panic. Every return, resume and unwind to
the caller must have no remaining obligation. Abort on double panic
has no caller postcondition. Closing the finite state set under each
successor checks every finite path through the projected loops.

Assume MIR text and the restricted reader faithfully expose edges and
owner uses, checked references exclusively target this vector, push
preserves initialized elements and valid length on unwind and moves the
token on success, allocation failure aborts or unwinds, and destructors
consume a valid value. A resize may relocate storage. No pointer into it
is assumed stable across push. Trust Rust for provenance, move validity,
UTF-8, nonescaping reborrows, zero-sized fields, final result movement
and drops inside callees. Receiver numbers are pinned for regression
detection only. No proof of alias freedom or native frame offsets.
