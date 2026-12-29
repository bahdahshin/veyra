# Private observation scoring

Follow the BAH-163 consent gates and frozen BAH-166 guide first. Keep all
individual records in approved private storage outside Git and CI. Use
`checks/bah-177/score INPUT NEW_ROWS` to project session data to BAH-159
format. This permits baseline-only analysis before retesting. Run the required
validator after retests. Neither tool can establish consent or real participation.

Use one whitespace-separated line per task, no header, in enrollment order.

| Fields | Meaning |
| --- | --- |
| 1–4 | P plus eight random uppercase alphanumeric characters, predict/edit/repair, before/after, original presentation order AB/BA alternating from AB |
| 5–9 | First unaided attempt, final compile, correct output, preserved proof and replay, final diagnostic interpretation. Use pass/fail. Use - for compile and replay in prediction and for interpretation outside repair. |
| 10–13 | Whole elapsed seconds up to 300, retries, help requests, delivered hints (0 or 1). Record each attempt even when a participant changes their mind before running. |
| 14 | First hesitation category or -. Choose width, binding, proof, branch, buffer, call, diagnostic, placement or other. |
| 15–17 | Only on baseline prediction, score the earlier paired reading for current width, proposed width and ability to identify the executable spelling as pass/fail. Otherwise use three dashes. |

Do not count a failed build as successful output or replay. A pass requires all
applicable final checks. Record a failed or uncompleted required check as fail.
Keep first attempts and help separate from final success. Code additional
hesitations and exploratory answers (borrowing, missing case, incompatible
shapes and implicit transfers) separately from scores, model benchmarks and
consent. Review those notes for recurring themes before deciding on retests.

Run `checks/bah-177/run` for synthetic controls only.
