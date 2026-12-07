# Worker notes: QUAD-SVERIF-FIX-R3-5-EXAMPLES-TOLERANCE-AUDIT

Plan: read AGENTS.md, report.md, tests/doc_examples.rs, tests/sverif.rs, fresh_points.py.
Add one example per public item and precision to doc_examples.rs; add an allowance audit
table to report.md (D7.3); add mpmath O column to fresh_points (D7.5); update D6.2/D7.3/D7.5 rows.
Keep tools/gate.sh green. Tests only, no library change.

- start: reading files.
- 2026-12-07T08:10:44Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-8ee9631f6ddf46a898bbae0d014120ec.md.
- added item_examples! macro (33 items x f64/f32) + coverage test; fixed trivial casts and qagp lookup; 84 pass. Next: mpmath column.
- mpmath column added (370 rows, all agree with Decimal O); sverif 34 pass at unchanged tol. Next: allowance audit table in report.md.
