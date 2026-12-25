# Worker notes: QUAD-USER-PAGES-HAVE-NO-INTERNAL-TEXT

Plan: find internal words (task names, "plan row", private file names) in the 18 named spec/src lines, rewrite them per the rules, add tools/check_user_text.py with a self-test, wire it into tools/gate.sh, run only the focused checks.
Why: the site copies spec citations to function pages; users cannot look up task names.
Found: the 18 lines, src/cubature.rs and tools/check_user_text.py + gate step were already done on the branch.
Did: reworded the via fields (14 spec files) to "the text that asked for this function; the source was not read".
Ran: check_user_text.py (self-test OK, clean); check_specs.py (43 specs consistent). Gate not run (time limit).
Done. Remaining: none.
