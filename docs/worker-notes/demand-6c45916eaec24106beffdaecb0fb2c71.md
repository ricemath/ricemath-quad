I will inspect the release install-text changes and the package dependency failure.
I will reproduce the relevant package check before changing its implementation.
I will keep the change focused and run the affected tests and gate steps only.
The full gate is reserved for the factory, as required by this run.
The reported package failure does not reproduce: cargo package --no-verify --allow-dirty --offline passed; next I will run the unpacked-package tests and install-text checks.
The packaged Cargo.lock resolves ricemath-core 0.1.3 from the offline registry with its checksum; install-text validation and its self-test passed. Unpacked-package tests are still running.
The focused package file-list and size step passed (114 files, 597780-byte archive), and check_pages.py --self-test passed. No source edit is justified by the reproduced results so far.
