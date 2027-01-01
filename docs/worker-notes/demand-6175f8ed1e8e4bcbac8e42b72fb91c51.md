I will inspect the merged C number forms against the shared index and repository rules.
I will repair generated bindings and coverage checks only where this task requires them.
I will run focused tests and lint checks; the factory owns the full gate run.
The index has rounded ratio forms only for batch routines, which have no C binding; all current C f32 forms already exist. The new generation check fails as expected before its generator exists.
Generated all existing single-precision boundary groups and 34 index-based C calls. Initial compilation exposed documentation and qualification lints in generated tests; fixed those in the generator and reran.
All 35 generated C index examples pass. Tightened coverage to reject removed plain/f32 declarations and newly requested ratio forms. Added explicit C omissions and executable double/float examples to both user pages.
Header inventory remains 85 functions, so no downstream exclusion names are needed. Header generators, 13-language coverage, Ada and wasm coverage, and all 20 fixture checks pass. Full workspace tests are now running after lint fixes.
Workspace clippy passes with warnings denied. Generator ruff and repository lint checks are clean. PHP coverage initially needed the release library; built it and reran PHP coverage and the executable C documentation examples.
C user-page replay passes all 21 examples. PHP calls all 88 header declarations; shared coverage reports 85 non-helper functions. Java and Kotlin coverage are being checked while the workspace test build continues.
Java coverage passes for all 88 C declarations. Added a direct check that every excluded binding is named on both C user pages; the generator also refuses unknown exclusions. Full gate remains reserved for the factory.
The requested one-time workspace test run stopped at three existing tests/lint_script.rs cases: sandbox command wrappers cannot find python3 on their isolated PATH. Kotlin coverage passes all 88 declarations. Running the C suite separately to verify all affected bindings and fixture replays.
