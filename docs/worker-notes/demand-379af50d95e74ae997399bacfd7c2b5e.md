I will inspect the shared replay comparisons and the C package test wiring.
I will exercise the eight listed mutations through tests in the permitted new test file.
I will document any survivors with code-based reasons and keep production sources unchanged.
I will run focused checks and the repository gate before handing in the result.
The eight targets compare immutable fixture bounds; shared reachability checks skip under the C manifest. I will add direct embedded-fixture boundary proofs without changing shared helpers.
Added the focused test target with embedded generated fixtures and scalar/sum reachability checks for both precisions; the first focused run is compiling. The mutation baseline passed.
Both focused precision tests passed in 0.08 seconds and focused Clippy passed; documented all eight immutable-fixture equivalents. The full gate and mutation campaign are running.
The gate has passed fixture integrity, formatting, workspace Clippy and language lint checks and reached workspace tests; mutation results are still pending.
The mutation run has reported the first two listed Kronrod survivors, consistent with equivalence; workspace tests are passing so far. No production or protected files were edited.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
The gate passed Rust, C and WebAssembly checks but staticcheck failed writing its read-only default cache. I will rerun with XDG_CACHE_HOME under ignored target/; this changes no repository configuration.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
The full gate passed with XDG_CACHE_HOME under target/ and ended GATE GREEN. Mutation testing has also confirmed the listed halves-sum survivor; the campaign continues.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
Validation monitoring continues: collecting mutation results and gate output; no additional source changes are needed.
The initial mutation campaign hit disk quota near its end; --iterate completed the remaining nine (eight documented equivalents, one caught, no timeouts). I recorded this limit and am rerunning the green gate after mutation testing.
The final gate is running after the completed mutation rerun; I am checking its result with the writable cache workaround.
Final gate after mutation testing passed and ended GATE GREEN; both precision proofs pass and all eight survivors are documented equivalents. Work is complete.
