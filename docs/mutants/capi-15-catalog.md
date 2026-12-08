1 not caught before this row; 1 killed by this row; 0 equivalent.

`class_display_writes_the_fixture_class_name` in `capi/tests/mutants_15_catalog.rs` includes the
shared catalog through `#[path]`, formats the class of each catalog problem with `{}`, and compares
the text with the `class` column of the generated fixture row with the same id. No mutant is
equivalent. Production code is unchanged.

| Location | Mutation | Reason |
|---|---|---|
| `tests/common/catalog.rs:159:9` | replace `<impl Display for Class>::fmt -> core::fmt::Result` with `Ok(Default::default())` | The mutated `fmt` writes no text, so `format!("{}", class)` is empty and differs from each non-empty fixture class name in `class_display_writes_the_fixture_class_name`. |
