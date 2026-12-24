# X02: double-exponential rule for oscillatory integrals

Status: **built in Rust** by the row QUAD-OSCILLATING-INTEGRALS-RS: `ooura_sin`, `ooura_cos`, `filon_sin`, `filon_cos`. See `docs/expansion/oscillating-integrals-rs.md`. The text below is the earlier search result and reasons; they no longer hold for Rust. Other languages: not built yet.

## Search result (src/ at this head)

Present: `tanh_sinh`, `exp_sinh`, `sinh_sinh` (double-exponential rules for a finite range, a
half-line and the whole line; no oscillatory weight). Absent: any Ooura-Mori style rule
for `integral f(x) sin(wx)` or `cos(wx)` over `[a, inf)`.

## Function list

| Function | Status | Reason |
|---|---|---|
| Ooura-Mori double-exponential rule for Fourier-type integrals (name would carry the abbreviation `om`, for example `om_fourier`) | left out | See below. |
| `tanh_sinh`, `exp_sinh`, `sinh_sinh` | already present | `src/tanh_sinh.rs`, `src/exp_sinh.rs`, `src/sinh_sinh.rs` |

## Reasons for leaving out

1. **Owner rules in AGENTS.md.** Section 3.1 says a row edits only its own module, test and
   spec files and adds nothing to `src/lib.rs` or `Cargo.toml`. A new public function needs a
   `pub mod` line in `src/lib.rs`. Section 2.2 forbids a row to change `tests/fixtures/`,
   `tests/common/`, `tools/` and `src/generated/`, and Section 5.3 requires routes O, X and P
   through `tests/common/replay.rs` for every public function, and Section 2.1 forbids typing
   a reference value by hand. A new function therefore needs a generator change that this row may not make.
2. **Scope decision.** PLAN.md (line 36) lists oscillatory rules as "later, not in 0.1"; the
   excluded scope is also named in `docs/sverif/dod.md` (D1.12). `docs/sverif/expansion.md`
   rows 8 and 9 plan the QUADPACK `qawo`/`qawf` route first.
3. **Citation rule (AGENTS.md Section 4).** The Ooura-Mori papers were not read in this
   run (offline), so no equation or page locator can be written. The nodes and weights of the
   rule depend on those formulas; they must not be guessed.

## What a later row needs

- An owner decision that adds the rule to the scope, with a row that may edit `src/lib.rs`.
- A change of `tools/oracle/` (mpmath, 60 digits) that produces the reference values for
  Fourier-type problems (for example `integral_0^inf sin(x)/x dx = pi/2`), with the source
  papers added to `PROVENANCE.md` and read first.
- Then the module, its spec and its test file in the crate conventions (`Float`, `no_std`,
  `libm`, `Options`, `Outcome`).

C and wasm/TypeScript: nothing built in the Rust part, so no C ABI (capi/) or wasm/TypeScript export is added for this part.

Python (ctypes and pyo3): nothing built in the Rust part, so no Python binding is added for this part.

Ada and Perl: nothing built in the Rust part, so no native Ada port (ada/) or Perl binding (perl/) is added for this part.

Go: nothing built in the Rust part, so no Go port (go/) is added for this part.

MATLAB/Octave and Excel (Office.js and XLL): nothing built in the Rust part, so no MATLAB/Octave function (matlab/), Office.js custom function (excel/) or XLL function (excel-xll/) is added for this part.
