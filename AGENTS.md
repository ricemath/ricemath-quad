# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points Q1 to Q12, rows).

## 1. Sources (provenance)

1. Read only the code sources in `PROVENANCE.md` (today: the QUADPACK files of netlib, public
   domain, for the algorithms; scipy 1.16.3, BSD-3-Clause, for route X and the even-n Simpson
   rule; mpmath and numpy for the oracle). To add a source: check its licence, then add a row to
   `PROVENANCE.md` first.
2. **Source denylist. Do not read, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL (it holds a QUADPACK translation) and any other GPL or LGPL code, the source of
   Boost (it holds tanh-sinh and Gauss-Kronrod code).
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures. Write "the formula is published in ..."; never write that a paper makes a work public domain.
3. Write the Rust code new from the algorithm in the spec and the QUADPACK file it names. Keep the
   QUADPACK order of operations where the spec says so (the fixtures of the rules depend on it).
4. Dependencies of the library: `libm`, and the shared number crate (alias `num_core`) from the
   checked copy `vendor/generated/num-core/`. No other dependency, no dev-dependency and no
   other ricemath crate without the owner's approval. Tests may call `libm`.
5. Code and comments name no build box, no person other than the copyright holder and the authors
   of cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) and the node tables (`src/generated/tables.rs`) are made by
   `tools/oracle/gen_fixtures.py` from `tools/oracle/rules.py` and `tools/oracle/problems.py`.
   Never type a fixture value or a table value.
2. Rows may not change `tests/fixtures/`, `tests/common/`, `tools/` or `src/generated/`. If a
   fixture looks wrong, report it in the answer of the row. Do not "fix" the fixture to make a
   test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file, of `src/generated/tables.rs`
   and of the generator sources. `tools/check_fixtures.py` (standard library, in the gate) finds a
   hand edit.
4. A validation route must not call the code under test. Route O (mpmath at 60 digits) and route X
   (scipy in float64) share no code with the crate. Route P checks properties (counts, reversed
   limits, additivity, the honesty of the error estimate).
5. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy
   versions, the date and the precision. The tolerances of the routes are defined in that header
   and in `tests/common/replay.rs`, not in a test of a row.
6. The generator needs mpmath, numpy, scipy and the QUADPACK files. The gate does not run it and
   needs none of them.
7. The test problems are in `tools/oracle/problems.py` and in its Rust mirror
   `tests/common/catalog.rs`; `tests/catalog.rs` checks that the two agree.

## 3. One file set per row

1. A row edits only its own module files (`src/<module>.rs`, named in the stub doc), creates its
   own test files (`tests/<module>.rs`, named in the spec) and edits its own spec files
   (`spec/<name>.yaml`). It adds nothing to `src/lib.rs`, `src/float.rs`, `src/options.rs`,
   `src/outcome.rs`, `src/workspace.rs`, `src/gauss.rs`, `src/kronrod.rs`, `tests/common/`,
   `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`.
   Exception: a row with the key tail `C-LIBRARY-*` or `WASM-*` is not a function row: it edits exactly the file set that its text names (also `Cargo.toml`, `Cargo.lock`, `tools/gate.sh`, `README.md`, `CHANGELOG.md`, `PLAN.md`), and never `tools/oracle/`, `tools/check_fixtures.py`, `tools/check_specs.py`, `tests/fixtures/`, `tests/common/` or `src/generated/`.
   Java binding rows edit `java/`, `tools/gate.sh`, this file-set item, and the user page files named by the task; they may add up to 30 files.
2. The stub module doc gives the signatures to write. Keep them exactly.
3. When a function exists, set `status: implemented` in its spec. `tools/check_specs.py` checks
   this.
4. A row adds at most 800 lines outside `tests/fixtures/` and `src/generated/`, and at most 3 new
   files. No `unsafe`, no new `allow` of a lint, no `todo!()`, no `unimplemented!()`.
   Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary or the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `forbid(unsafe_code)` in the default build; only the opt-in feature `simd` compiles `src/simd/`, each unsafe block with `// SAFETY:`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new
   file in the repository root is not saved by the factory. Every root file of release 0.1 is in
   the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed
   by the row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read
   it), `via` (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing
   locator is written `missing`. The QUADPACK book and the papers were not read for the seed.

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All
   transcendental math goes through `libm` (through the `Float` trait), so results are
   bit-identical on every platform.
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested
   through `tests/common/replay.rs`.
   A new public function also comes with its entry in `docs/bibliography/functions.toml` and its
   method section in `docs/methods/`, or with a line in `docs/missing-citations.txt` (never a new
   name in `docs/bibliography/first-gaps.txt`). `python3 -I tools/bibliography.py --check` is in the gate.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo
   `--offline --locked -j 2` and needs only cargo and python3 (standard library).
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other
   project's tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum; `go/internal/generated/` counts as generated.
8. The Perl dist `perl/` (Math::RiceMath::Quad) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
9. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `QUAD`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

10. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

11. The MATLAB/Octave functions (`ricemath.quad`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

12. The Kotlin package `kotlin/` (`com.ricemath.quad.kotlin`) is a thin layer over the Java classes in `java/`: no calculation and no native call of its own. Kotlin rows edit only `kotlin/`, `docs/language-coverage.md` and the user pages they name, keep the Kotlin step of `tools/gate.sh` green, and fail the gate when `kotlinc` is missing (no skip, no download); build output goes to `target/kotlin`.

13. The PHP package `php/` (`RiceMath\Quad`, PHP 8.2 or later, `ext-ffi`, no other package) calls the C library through FFI: no calculation of its own. `tools/gen_php.py` makes `php/src/declarations.h` from the C header (the gate runs it with `--check`; never edit the file by hand). PHP rows edit only `php/`, `tools/gen_php.py`, `docs/language-coverage.md` and the user pages they name, keep the PHP step of `tools/gate.sh` green, and fail the gate when `php` is missing or has no `ffi` (no skip, no download); build output goes to `target/php`.

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, rows, later work |
| `src/float.rs`, `src/options.rs`, `src/outcome.rs`, `src/workspace.rs` | The shared API (seed; rows do not edit) |
| `src/gauss.rs`, `src/kronrod.rs` | Gauss-Legendre and the six Gauss-Kronrod pairs (seed) |
| `src/generated/tables.rs` | Node and weight tables (generated) |
| `src/<module>.rs` | One module per row; the stub doc names its row and signatures |
| `tests/common/` | Test catalog and replay helpers (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The rules, the problems and the generator (mpmath, numpy, scipy) |
| `spec/` | One spec per public function |
| `docs/` | Generated reports (made by rows) |

## 7. C library error details

- Computing functions take `rm_quad_error_detail *detail` last; null is allowed.
- No detail: `rm_quad_options_default`, `rm_quad_options_default_f32`, `rm_quad_error_kind`, `rm_quad_error_kind_name`, `rm_quad_code_name`, `rm_quad_status_name`, `rm_quad_version`, `rm_quad_gauss_legendre_order_count`, `rm_quad_gauss_legendre_order`, `rm_quad_pair_points`.
- Use `Fault` for errors, `fault_of` for core errors, `fault_at` for C checks and `finish` to write the whole detail once (zero on success) and return its code; never read detail.
- Write order: null checks, C checks, core call, output, detail, return.
- Field: `f` for non-finite callback values; argument name for null pointers; `pair`, `limit` or `n` for C checks; empty for core invalid input, panic or unknown errors.
- No stored state; each call in progress owns disjoint output and detail storage.

## 8. Ada rows (`ada/`)

1. An Ada row edits only `ada/`. The gate steps for Ada are in `tools/gate.sh`; Ada rows do not edit it.
   A package is one spec and one body. A row may add up to 8 new files under `ada/`.
2. Build output goes to `target/ada`, never to `ada/`. Float code uses `SPARK_Mode => Off` with a one-line reason.
3. Write a lint exception as `pragma Warnings (Off, "text")` or `pragma Annotate (GNATcheck, Exempt_On, "rule", "reason")`, with the reason on the same line. Never switch a warning off for a whole unit.

## 9. Swift rows (`swift/`)

1. A Swift row edits `swift/`, `tools/gen_swift.py`, `tools/gate.sh`, `docs/language-coverage.md` and the user pages that the task names. `swift/Sources/RiceMathQuad/Quad.swift` is made by `tools/gen_swift.py`; do not edit it by hand.
2. The manifest has no `unsafeFlags`; the tests have no skip call. Build output goes to `target/swift`, never to `swift/.build/` (listed in `.gitignore`).
3. A missing tool, library file or symbol is a failure of the gate, not a skip.

## 10. Visual Basic rows (`vb/`)

1. A Visual Basic row edits `vb/`, `tools/gate.sh`, `tools/check_pages.py` and the user pages that the task names. Visual Basic has no wrapper of its own: it calls the C# assembly `RiceMath.Quad`.
2. `vb/example/` holds the example that the page `vb/README.md` shows; the gate compares the page with it. `vb/tests/` holds a plain test program (no test package).
3. Build output goes to `target/vb`, never to `vb/`. A missing tool (`dotnet`) is a failure of the gate, not a skip.

## One file for each writer

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME`
(std::process::Command, current_dir CARGO_MANIFEST_DIR), so that `cargo test --offline` also passes in a fresh clone where
`tools/parts.py --write` never ran; use no `include_str!` and no read_to_string of a joined file.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to `src/generated/` and the list to `docs/number-forms/MODULE.tsv`. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when `docs/number-forms.tsv` exists.

In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal. A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
