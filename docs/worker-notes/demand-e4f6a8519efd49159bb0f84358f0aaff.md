I will inspect the plan, provenance and pinned generation workflow before changing the table emitter.
I will preserve generated constant bits and fixture bytes, and remove only lint expectations made unnecessary by the emitter change.
I will verify focused checks, baseline checks and the declared gate, recording any environment limitations.
Located the emitter and two module-level lint expectations; system Python lacks mpmath, so I am locating the pinned offline oracle environment before regeneration.
Both new Rust presentation regressions fail on the original tables. Updated only emitter formatting, removed the two matching expectations and reduced their baseline count.
The initial gate reached formatting checks and found only the new test's rustfmt layout; corrected it. Existing auxiliary oracle environment has newer packages and cannot be used for pinned regeneration.
