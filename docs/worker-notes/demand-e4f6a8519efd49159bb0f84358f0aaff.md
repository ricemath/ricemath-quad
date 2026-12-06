I will inspect the pinned generator workflow and the lint baseline for generated Rust tables.
I will change the emitter, regenerate through the documented workflow, and remove resolved expectations.
I will verify unchanged floating point bits and fixture bytes, then run the declared gate.
The task explicitly authorizes the generator, generated tables, matching expectations, and manifest source hashes.
Reproduced both formatting regression failures and 916 generated-table Clippy findings; the emitter is already fixed but its output and manifest were not regenerated.
Initial gate reaches fixture integrity and fails on the stale rules.py hash. Cached oracle packages found so far are newer than the pinned versions; checking remaining local environments before deciding how to regenerate safely.
Stopped: pinned oracle dependencies and matching QUADPACK files are unavailable locally; no table or fixture was hand edited, and no network was used. NEEDS_OWNER.json requests provisioning or a narrowly scoped network exception.
