Previously uncaught: 139; killed by this row: 0; proven equivalent: 0.

All 139 survivors remain unresolved pending owner scope clarification; none is classified as equivalent.

Baseline: cargo-mutants 27.1.0, offline, C package, the packet catalog path,
no shuffle, two jobs (the repository CPU limit), output under target/mutants-capi-2.
The complete run tested 140 mutants: 139 missed, one unviable, zero timeouts.

The packet permits a cfg(test) module in the named catalog file but also explicitly
forbids editing tests/. The catalog is tests/common/catalog.rs after path resolution.
Its name and lookup helpers have no exported C caller. capi/tests/replay.rs imports
that catalog privately and supplies the same integrand to both the C and core calls,
so matching their bits alone cannot detect shared integrand changes.

The optional capi/src/catalog.rs exports evaluation callbacks only; it does not
expose names, classes, bounds or lookup. A new integration test importing the shared
catalog directly also needs lint exceptions for existing shared support, whereas
this packet forbids new exceptions and forbids changing the lint baseline in tools/.

An experimental new integration test was removed after compilation and Clippy exposed
these access and lint constraints. No production or existing test file is changed.
No production defect has been established.

Recommended scope clarification: permit a cfg(test) module in tests/common/catalog.rs
only, with independent generated-fixture metadata and probe checks, exact step
boundary checks, and lookup identity checks; keep its production code unchanged.

The inventory below records every MISSED entry, not equivalence claims.

| Location | Mutation | Checkable reason coverage remains unresolved |
|---|---|---|
| `tests/common/catalog.rs:43:9` | `replace Family::name -> &'static str with ""` | The helper supplies fixture metadata and has no exported C caller. |
| `tests/common/catalog.rs:75:9` | `replace Family::f -> f64 with 0.0` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:75:9` | `replace Family::f -> f64 with 1.0` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:75:9` | `replace Family::f -> f64 with -1.0` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:43:9` | `replace Family::name -> &'static str with "xyzzy"` | The helper supplies fixture metadata and has no exported C caller. |
| `tests/common/catalog.rs:79:29` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:79:29` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:80:26` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:80:26` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:80:33` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:80:33` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:80:44` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:80:44` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:80:40` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:80:40` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:81:29` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:81:29` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:82:23` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:82:23` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:82:34` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:82:34` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:28` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:28` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:55` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:55` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:42` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:42` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:34` | `replace - with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:34` | `replace - with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:47` | `replace - with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:47` | `replace - with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:62` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:83:62` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:85:36` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:85:36` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:85:28` | `replace - with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:85:28` | `replace - with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:86:25` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:86:21` | `delete - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:86:25` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:88:34` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:88:34` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:89:26` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:89:43` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:89:26` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:89:43` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:89:38` | `replace - with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:89:38` | `replace - with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:89:50` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:89:50` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:90:32` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:90:32` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:90:39` | `replace - with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:90:39` | `replace - with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:91:32` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:91:32` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:91:39` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:91:39` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:92:32` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:92:32` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:93:28` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:93:28` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:94:30` | `replace - with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:94:30` | `replace - with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:95:24` | `replace - with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:95:24` | `replace - with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:96:31` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:96:31` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:96:41` | `replace - with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:96:41` | `replace - with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:98:22` | `replace < with == in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:98:22` | `replace < with > in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:98:22` | `replace < with <= in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:104:38` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:104:38` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:104:44` | `delete - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:105:31` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:105:31` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:105:44` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:105:44` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:105:39` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:105:39` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:106:34` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:106:34` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:106:41` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:106:41` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:106:45` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:106:45` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:107:25` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:107:25` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:108:25` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:108:38` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:108:25` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:108:38` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:108:33` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:108:33` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:108:45` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:25` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:108:45` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:25` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:32` | `replace + with - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:44` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:32` | `replace + with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:44` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:40` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:40` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:36` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:109:36` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:110:31` | `replace * with + in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:110:31` | `replace * with / in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:110:27` | `delete - in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:111:23` | `replace / with % in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:111:23` | `replace / with * in Family::f` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:131:9` | `replace Class::name -> &'static str with ""` | The helper supplies fixture metadata and has no exported C caller. |
| `tests/common/catalog.rs:131:9` | `replace Class::name -> &'static str with "xyzzy"` | The helper supplies fixture metadata and has no exported C caller. |
| `tests/common/catalog.rs:159:9` | `replace Problem::f -> f64 with 0.0` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:159:9` | `replace Problem::f -> f64 with 1.0` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:159:9` | `replace Problem::f -> f64 with -1.0` | The C replay supplies this same integrand to both the C and core evaluations. |
| `tests/common/catalog.rs:167:24` | `replace == with != in problem` | The helper selects by ID, but the C replay compares both paths using its same selection. |
| `tests/common/catalog.rs:249:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:258:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:275:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:294:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:303:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:312:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:321:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:330:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:456:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:491:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:500:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:509:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:518:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:545:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:555:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:636:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:690:12` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:698:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:707:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |
| `tests/common/catalog.rs:815:19` | `delete -` | This catalog initializer is shared by both sides of the C replay comparison. |

Verification: workspace tests passed. The gate retry with writable process-local
caches passed Rust, C, Go, ctypes, pyo3 and Perl checks, then failed Prettier
on the unchanged, protected excel/tests/addin.test.ts. The default cache path
also caused the initial gate attempt to stop at staticcheck. Neither failure
is repaired by changing files outside this row. GATE GREEN was not reached.
