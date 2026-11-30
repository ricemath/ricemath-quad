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

The Rust code is written new from the algorithm of each spec and the QUADPACK file it names.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and
any other GPL or LGPL code, the source of Boost. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL
library, of Numerical Recipes or of Boost while writing this repository.
