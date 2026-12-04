Previously uncaught: 255; killed by this row: 0; proven equivalent: 0.

The packet cannot be completed within its current test scope. The initial
cargo-mutants 27.1.0 run finds 283 mutation candidates at the current head.
The unmutated C package baseline passes; initial mutations of `num`, `opt`
and `list` are reported MISSED. The run is stopped after confirming the scope
mismatch, so these are not final mutation totals.

| Location | Mutation | Checkable reason this remains unresolved |
|---|---|---|
| `tests/common/replay.rs:23` | Replace `num` with `0.0`, `1.0` or `-1.0` | These change parsing but no exported C function calls this helper. |
| `tests/common/replay.rs:29` | Replace `opt` with a constant or invert `!=` | These change optional parsing but the C replay implements its own fixture parsing. |
| `tests/common/replay.rs:33` | Replace `list` with a constant vector | These change list parsing but `capi/tests/replay.rs` calls its own `list`. |

These survivors are **not classified as equivalent**. They are unused by the
selected package, but a test of the shared replay can observe their changes.
The remaining packet entries are unresolved, not presumed killed or equivalent.

`capi/tests/replay.rs:27` imports only the catalog from its `common` module;
its local `rows`, `number`, `list` and `replay!` implement the actual C replay.
`capi/tests/threads.rs:24` also imports only the catalog. The optional
`capi/src/catalog.rs` exports catalog callbacks, not shared replay helpers.

Calling the public shared replay helpers from a new C integration test does not
solve the full scope: `tests/common/replay.rs:50` builds the fixture path from
`env!("CARGO_MANIFEST_DIR")`, which is `capi/` in this package. Its readers
therefore look in `capi/tests/fixtures/`, not the existing root fixture directory.
The packet forbids modifying the shared helper, root tests, existing C tests,
and fixture files. No production defect has been established.

Owner decision needed: authorize root-package replay tests with the correct
manifest directory, or retarget this packet to the C implementation actually
called by the exported functions. Neither change is made in this row.
