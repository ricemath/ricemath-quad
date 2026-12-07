Investigate finite midpoint overflow in Gauss and Kronrod rules within the assigned scope.
Enable the existing regression and add large/reversed interval checks for both float widths.
Preserve ordinary-input operation ordering and fixture tolerances; run focused tests then the gate.
Enabled the midpoint regression with an interval-membership assertion; both rule implementations use overflowing sums. Checking scaled linear closed forms for all orders/pairs, including reversed and opposite-sign bounds.
Confirmed the enabled regression and new f32/f64 Gauss tests fail before the fix. Added shared interval geometry with overflow-only fallbacks; focused rule and verification tests are running.
Focused tests passed: Gauss 26, Kronrod 25, verification 28; new tests each finish below one second. The gate has passed fixture integrity, spec checks, formatting and reached workspace clippy.
Reviewed the final arithmetic and test changes; whitespace checks pass. Gate has passed lint checks and is building/running the workspace tests; no fixtures, tolerances, generated values or gate settings changed.
Gate exposed batch callback-payload compatibility for overflowing widths. Narrowed the helper to the requested midpoint defect and retained original half-length arithmetic; mixed-sign tests now use representable widths. Rechecking focused tests and batch compatibility before restarting the gate.
The midpoint-only fix passes all focused suites and batch special-value compatibility. Restarted the complete gate with the final implementation; ordinary sums still use the exact original multiply-after-add ordering.
Complete workspace tests and the committed validation-report comparison pass with the final midpoint fix. Gate continues through no_std and SIMD/cross-target checks, then binding replays.
Host no_std tests, documentation, microcontroller build and SIMD suites pass. Scalar/SIMD batch comparisons remain bit-identical; the gate is checking aarch64 under QEMU before C and WebAssembly replay.
Gate passed Rust, cross-target, C smoke and WebAssembly bitwise fixture replays, then staticcheck hit a read-only default cache directory. Rerunning the unchanged gate with XDG_CACHE_HOME set to target/gate-cache inside the checkout.
Gate rerun with a writable cache is continuing; monitoring output for completion or a concrete failure.
Gate rerun with a writable cache is continuing; monitoring output for completion or a concrete failure.
Gate rerun with a writable cache is continuing; monitoring output for completion or a concrete failure.
Gate rerun with a writable cache is continuing; monitoring output for completion or a concrete failure.
Gate rerun has passed Go lint/race/cross-build checks and ctypes binding tests; remaining package checks continue with the writable cache.
Finished: unchanged project gate exits 0 with last line GATE GREEN using XDG_CACHE_HOME="$PWD/target/gate-cache". Midpoint regression enabled; large/reversed f32/f64 tests pass for every order/pair, with fixtures and tolerances unchanged.
