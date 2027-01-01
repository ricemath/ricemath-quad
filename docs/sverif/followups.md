# Open follow-up after independent recheck, 2027-01-01

KEY_TAIL: SVERIF-FIX-R4-5-PINNED-SOURCE-RUN
DISPOSITION: OPEN
FINDING: F3, grade B, D1.10
TITLE: Compare declarations and rule order with the permitted pinned QUADPACK sources
BLOCKER: The NOTICE-pinned QUADPACK files are not supplied in this offline checkout.
The source is permitted public-domain material; the limit is missing input, not a licence prohibition.
No prohibited substitute source was consulted. D1.11 is closed separately by the installed
SciPy 1.16.3 export inventory in report.md.
PROOF: `python3 -I tools/sverif/fresh_points.py --require-oracles` succeeds, but its header
says `upstream none` and the generated table contains zero source_decl/source_gk rows.
`source_rule_tables_f64`, `source_rule_tables_f32` and `source_declarations_map_or_skipped`
return successfully without source comparison. These outcomes are not verification of D1.10.

Given the permitted files pinned by NOTICE, when the generator runs with
`--upstream-src <supplied-directory> --require-oracles`, then it must verify their hashes
and generate source_decl and source_gk rows. Given those rows, when
`mw-test --full tests/sverif.rs` runs, then source declarations, weights, nodes and callback
order must be compared in both precisions. Record actual comparison counts before closing F3.
No library repair is requested by this follow-up.

The numerical routes, allowance repairs and bindings were rechecked; F1, F2 and F4 are closed
with commands and results in report.md. The full gate remains a factory validation step,
not a claimed local pass.
