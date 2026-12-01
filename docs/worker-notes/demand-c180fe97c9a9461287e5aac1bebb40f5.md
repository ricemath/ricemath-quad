Read the repository rules and compare the requested workflow with the local gate.
Add release-only CI and platform instructions within the assigned file scope.
Validate the workflow structure and run tools/gate.sh; record any runner limits.
Added the release workflow and platform guide. The gate checks its final streamed line without reading a logfile; C linker flags match the local gate. Next: YAML and shell checks, then the full gate.
Focused validation passed: YAML parsing, release-only triggers, permissions, matrices, conditional C smoke steps, Bash syntax, and documentation. The full local gate is running; hosted native and QEMU jobs cannot run here.
The gate passed fixtures, specs, formatting, clippy, lint checks, workspace tests, fixture replay, and no_std host tests. actionlint and PowerShell are absent, so hosted Windows execution remains unverified. Waiting for documentation, target, C, WebAssembly, and Go checks.
The first gate run passed Rust, C (159 smoke checks), and WebAssembly replay, then stopped because the default Go build cache is read-only. Retrying the unchanged gate with GOCACHE and GOLANGCI_LINT_CACHE under /tmp.
The second gate run passed Go build, vet, and formatting, then staticcheck hit its separate read-only cache. Retrying with XDG_CACHE_HOME and STATICCHECK_CACHE under /tmp as well; repository code and gate remain unchanged. Gate marker edge-case checks also passed.
The gate now passes Go static analysis with zero issues using writable temporary caches. It is running race tests, benchmarks, and cross builds. No source, fixture, dependency, or gate file changed.
Complete: tools/gate.sh exited 0 with final line GATE GREEN after redirecting Go caches to /tmp. YAML, workflow structure, Bash syntax, and final-line failure cases passed. Hosted native and cross/QEMU runs await release CI; actionlint and PowerShell are unavailable locally. Only the requested workflow, platform guide, and required worker notes were written.
