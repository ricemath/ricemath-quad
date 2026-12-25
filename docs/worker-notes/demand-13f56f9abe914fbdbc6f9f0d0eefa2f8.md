# Worker notes: QUAD-USER-PAGES-HAVE-NO-INTERNAL-TEXT

Plan: find internal words (task names, "plan row", private file names) in the 18 named spec/src lines, rewrite them per the rules, add tools/check_user_text.py with a self-test, wire it into tools/gate.sh, run only the focused checks.
Why: the site copies spec citations to function pages; users cannot look up task names.
