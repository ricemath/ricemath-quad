# worker notes demand-4e138e6ac9ce42dc981e61cef9aacb1d
- Plan: remove task names, 'plan row' and private file names from 18 citation/comment lines in spec/ and src/cubature.rs.
- Then add tools/check_user_text.py with self-test and a gate.sh step.
- Run only the focused checks (not whole gate).
- 18 citation/comment lines edited (perl). next: check_user_text.py + gate step
- added gate step + check_user_text.py (clean). next: check_specs.py + focused tests
- focused checks passed: check_user_text self-test+run, check_specs.py, cargo test validation_pages (26 ok). committing.
