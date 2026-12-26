# Sources and methods register

Every public function shows where its method comes from and how it works inside. The statement
must be true, so a gap stays visible until it is closed.

Files (hand-written data):

- `works.toml`: one table per work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were
  checked and the date, or `"no"`.
- `functions.toml`: one table per public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`,
  `refs` = list of `{work, locator, read, via, role}`, `note`. `read` is `direct`, `via` (then `via` is
  the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or
  see-also. `kind` is published, textbook, derived, definition, algorithm, constants or same-as
  (then `of` = the plain function and there are no refs).
- `docs/methods/<module>.md`: one section per function that is not same-as.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line per function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with a `Definition:` or `Derivation:`
paragraph in its section; or another kind with a ref that has a locator and `read` direct or via; or
same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has
`read: none` and `locator: "missing"`.

Generated files (do not edit by hand): `works.bib`, `docs/pages/bibliography.md`, the `# References`
part of each rustdoc, the `Sources` line of each section of `docs/pages/functions.md` and the
counts line of `README.md`.

```
python3 -I tools/bibliography.py --write   # make the generated files
python3 -I tools/bibliography.py --check    # the gate step
python3 -I -m unittest discover -s tests/bibliography -p "test_*.py"
```

`--check` fails, with the name and what to write, when a public function has no entry and is not in
the gap list; a function that is not complete is not in the gap list; a complete function is in the
gap list; a gap name is not in `first-gaps.txt` or not in `src/`; a ref names no work; `via` or a
heading is missing; a direct or via ref has no locator; a spec citation with a `work:` key says more
than the register; or a generated file differs from `--write`.

Owner decision of 2026-12-25: use only public papers, government publications and open source works
whose licence fits MIT OR Apache-2.0. A function whose only source is a paid standard stays in the gap
list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25".
