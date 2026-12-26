# Bound aggregate proof work before supervised verification

Add an opt-in admission step after the existing source byte limit. Reject aggregate proof products above 65,536 cases before evaluating any proof. All admitted inputs still pass the regular checker under its process limits. The original frontend and system tools must be trusted. This limits local per-request work and leaves global scheduling and process isolation to the host.

From the project root run `./dev build --offline --locked` and `checks/bah-59/advance/run` with the pinned tools on PATH.

Build admit.rs as in run and set VEYRA_ADMISSION to the trusted absolute path of that binary before invoking checks/bah-59/bounded-check. Never take this setting from source. Admission has its own 15 second timeout.
