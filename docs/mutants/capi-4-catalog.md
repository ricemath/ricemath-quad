2 not caught before this row; 2 killed by this row; 0 equivalent.

`exported_catalog_len_is_the_problem_count` in `capi/tests/mutants_4_catalog.rs` calls the exported length and integrand. The length equals the shared catalog's problem count, which is greater than 1, and that length is the first index the integrand rejects. Indexes 0 and 1 match the catalog integrand, so neither constant is a plausible length. No mutant is equivalent. Production code is unchanged.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/catalog.rs:29:5` | replace `rm_quad_catalog_len -> u32` with `0` | The exported length is the problem count, and index 0 is a defined integrand, so a return of 0 fails `exported_catalog_len_is_the_problem_count`. |
| `capi/src/catalog.rs:29:5` | replace `rm_quad_catalog_len -> u32` with `1` | The exported length is the problem count, and index 1 is a defined integrand, so a return of 1 fails `exported_catalog_len_is_the_problem_count`. |
