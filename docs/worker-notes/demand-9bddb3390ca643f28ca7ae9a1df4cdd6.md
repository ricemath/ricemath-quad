# Worker notes QUAD-NUMBER-FORMS-INDEX
- Plan: read AGENTS.md, gen_number_forms.py, gate.sh number step.
- Run --check --complete and --join; add list for modules without one.
- Add tests/number_forms.rs (exact text from task), docs text in README/functions.md, lint checks.
- Focused tests only (no whole gate).
- Wrote lists for 14 modules; now filling ? reason cells.
- Lists written, check --complete passes; joined. Next: gate step, tests/number_forms.rs, docs.
- Build broken: generated code has Error without generics (E0107) and E0425; investigating generator.
- Fixed generator Error<f64> (line 483). Setting ratio '-' for generic-closure/const functions that the generator cannot write.
- Build green now; running tests/number_forms.rs and number_forms_discovery.
