# Retest and aggregate review

Follow BAH-163 and BAH-166 before collection. Use the pinned tools and an
offline locked compiler build. Keep individual data, copies and raw reports
in approved private storage. Run `checks/bah-179/report SESSION_DATA DECISIONS`
with BAH-177 session rows and an initially empty decisions file. Preliminary
reports exit nonzero on missing changes or retests. Never publish a partial
report as accepted evidence.

Review each primary code affecting two or more people on the same task.
Independently inspect secondary notes for additional recurring issues. Link
each primary group to a real revision issue. Record one row per group such as
`repair width BAH-123 ownership-reviewed proofs-reviewed` (illustrative ID).
Enter review markers only after checking explicit types, pure functions,
immutable values, borrowing, full proof domains, replay and results. These
markers are attestations. Independently inspect the linked change and repeat
those checks. Never weaken a contract to improve a score.

Use the withheld alternate packet for everyone affected. Preserve failed
outcomes and privately explain attrition. Do not invent after rows. Any
missing required retest remains unresolved. The report groups by task and
distinct participant via BAH-177 uniqueness. It reports paired changes,
first attempts, final successes without delivered hints, medians, hint
frequencies and unresolved counts. It runs the mandatory BAH-159 check on
the projected five-column rows. A nonzero exit invalidates acceptance.

Confirm sessions, timing, qualitative explanations, secondary retests and
deletion with an independent reviewer. Suppress identifying small groups
before sharing a BAH-163 summary. Run `checks/bah-179/run` for synthetic
missing, improved, regressed and zero-recurrence controls only.
