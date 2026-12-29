# Cross-check cursor witnesses before semantic review

[All eleven claims](../bah-162/status) remain blocked. After BAH-176 sign-off,
compare the historical trace mapping to an independently generated review
on an isolated analysis host. Preserve original files. In a working copy add
run/witness, then independently approve the expanded inventory per BAH-165.
Run `checks/bah-180/reconcile ORIGINAL REVIEWED_DIGEST SECOND_REVIEW`.

Use one space between fields, one row per cursor, in agreed cursor order.
Each row starts with the BAH-141 mapping fields (cursor, exact symbol, canonical
hex byte offset relative to symbol, caller, assumption reference), followed by
the literal historical, SHA-256 of object, SHA-256 of trace, lowercase hex
instruction bytes, trace location, state ID, live-object ID, predecessor
evidence ID, exceptional-edge evidence ID, proof steps ID, library ID and
outcome (blocked, supported or contradicted). Both analysts must derive these
coordinates independently, including decoding with a second tool. Keep proof
steps, library identities and the resolved records private. Never use the
current object or comparison baseline to populate the table.

The checker targets relocatable objects with unique symbols and 32-bit section
offsets using GNU objdump. Missing or ambiguous landmarks block comparison.
For erased or external operations without a mapped instruction, retain blocked
status and request original source or IR plus exact library identity for a
separate review. Do not invent offsets. No partial table can pass.

Run `checks/bah-180/run` for synthetic consistency controls. They use duplicate
copies for comparison and cannot establish independence, interpret machine
state, verify caller semantics or prove a claim. Require reviewers to validate
referenced records against the original trace, including each predecessor and
exceptional exit, before proposing a disposition change.
