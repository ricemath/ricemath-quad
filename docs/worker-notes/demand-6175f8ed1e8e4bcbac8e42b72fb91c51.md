I will inspect the merged C number forms against the shared index and repository rules.
I will repair generated bindings and coverage checks only where this task requires them.
I will run focused tests and lint checks; the factory owns the full gate run.
The index has rounded ratio forms only for batch routines, which have no C binding; all current C f32 forms already exist. The new generation check fails as expected before its generator exists.
Generated all existing single-precision boundary groups and 34 index-based C calls. Initial compilation exposed documentation and qualification lints in generated tests; fixed those in the generator and reran.
All 35 generated C index examples pass. Tightened coverage to reject removed plain/f32 declarations and newly requested ratio forms. Added explicit C omissions and executable double/float examples to both user pages.
Header inventory remains 85 functions, so no downstream exclusion names are needed. Header generators, 13-language coverage, Ada and wasm coverage, and all 20 fixture checks pass. Full workspace tests are now running after lint fixes.
Workspace clippy passes with warnings denied. Generator ruff and repository lint checks are clean. PHP coverage initially needed the release library; built it and reran PHP coverage and the executable C documentation examples.
