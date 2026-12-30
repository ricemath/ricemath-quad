# Provenance

Code sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| QUADPACK, netlib `https://netlib.org/quadpack/`: `dqk15.f`, `dqk21.f`, `dqk31.f`, `dqk41.f`, `dqk51.f`, `dqk61.f`, `dqk15i.f`, `dqag.f`, `dqage.f`, `dqags.f`, `dqagse.f`, `dqagi.f`, `dqagie.f`, `dqelg.f`, `dqpsrt.f` | downloaded 2026-11-29, sha256 in `NOTICE` | public domain | source and prologues | the algorithms, the order of operations and the error estimates; the data statements check the generated tables |
| scipy, `scipy/integrate/_quadrature.py` | 1.16.3 | BSD-3-Clause | source | the even-n rule of `simpson` (functions `simpson`, `_basic_simpson`) |
| scipy, `integrate.quad`, `integrate.tanhsinh`, `integrate.trapezoid`, `integrate.simpson` | 1.16.3 | BSD-3-Clause | documentation | route X, called by `tools/oracle/gen_fixtures.py` |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the node tables and the oracle (route O) |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 arithmetic in the generator |
| Piessens et al. 1983 (the QUADPACK book); Takahasi and Mori 1974; Wynn 1956; Cartwright 2017 | as published | not code | text | none of them was read for the seed (`read: none`, or `read: via` scipy) |
<!-- parts -->

| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public reference | interoperability facts only; owner-approved 2026-12-04 | no SDK files | XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention. No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. |

The Rust code is written new from the algorithm of each spec and the QUADPACK file it names.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and
any other GPL or LGPL code, the source of Boost. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL
library, of Numerical Recipes or of Boost while writing this repository.

## Methods and citation read states

The read states below are the states that [spec/](spec/) and [PROVENANCE.md](PROVENANCE.md) record.
They do not claim that this document consulted the papers. The full notices are in [NOTICE](NOTICE).

- QUADPACK, Robert Piessens, Elise de Doncker-Kapenga, Christoph W. Ueberhuber, and David K. Kahaner: [netlib Fortran routines](https://netlib.org/quadpack/), public domain; `read: direct`. Locators: the named subroutines' prologues and code, plus the rule data statements, as listed per spec.
- Piessens et al. (1983), *QUADPACK: A Subroutine Package for Automatic Integration*: `read: none`; locator: missing.
- Gauss (1814 and later texts), Gauss-Legendre rule: `read: none`; locator: missing. Repository table generator: `read: direct`; locators: `gauss_legendre`, `check_degree`, and `kronrod` in `tools/oracle/rules.py`.
- H. Takahasi and M. Mori (1974), *Double exponential formulas for numerical integration*: `read: none`; locator: missing. The exp-sinh and sinh-sinh specs also cite later double exponential papers with locator missing.
- P. Wynn (1956), *On a device for computing the e_m(S_n) transformation*: `read: none`; locator: missing.
- Classical Romberg, Simpson, and trapezoid methods: paper locators missing; `read: none` where the specs record a classical-method citation.
- scipy 1.16.3, BSD-3-Clause: Simpson source `read: direct`, locator: `simpson` and `_basic_simpson` in `scipy/integrate/_quadrature.py`. The reference-only `quad`, `tanhsinh`, and `trapezoid` citations record `read: none` (behaviour only, or numpy's trapezoid).
- K. V. Cartwright (2017), *Simpson's Rule Cumulative Integration with MS Excel and Irregularly-spaced Data*: `read: via` scipy's `simpson` references; paper not read; locator: missing.
- Genz and Malik, adaptive rule of degree 7 and 5 for a box: `read: none`; locator: missing. The rule is derived in `tools/oracle/gen_cubature.py` from the moment equations (exact rational arithmetic); the free squared vertex radius `c = 9/19` is a chosen value, not derived.
- mpmath 1.3.0 and numpy 2.3.5, BSD-3-Clause: documentation permitted for oracle generation; provenance records their use, without a separate `read` field. `libm`, MIT OR Apache-2.0, is the Rust dependency.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
