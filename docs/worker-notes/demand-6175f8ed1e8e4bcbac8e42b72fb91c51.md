I will inspect the merged C number forms against the shared index and repository rules.
I will repair generated bindings and coverage checks only where this task requires them.
I will run focused tests and lint checks; the factory owns the full gate run.
The index has rounded ratio forms only for batch routines, which have no C binding; all current C f32 forms already exist. The new generation check fails as expected before its generator exists.
Generated all existing single-precision boundary groups and 34 index-based C calls. Initial compilation exposed documentation and qualification lints in generated tests; fixed those in the generator and reran.
