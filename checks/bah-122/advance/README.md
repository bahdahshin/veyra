# Exercise supervised checker failure and resource boundaries

Test the real checker at the nesting limit and above the case budget, then inject timeout, address-space exhaustion and file-size failures through a fixture in a private directory. Assert no partial verification report escapes. Only bounded-check accepts source streams in this profile. Raw CLI, native execution and library entry points require trusted callers. The supervisor depends on GNU/Linux limits and a trusted working directory.

From the project root run `./dev build --offline --locked` and `checks/bah-122/advance/run` with the pinned tools on PATH.
