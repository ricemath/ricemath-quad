I will fix only the listed clang-tidy and cppcheck findings in the two allowed C files.
I will preserve test checks, call order, outputs, and run the C lint gate step if tools exist.
Clang-tidy first found remaining macro bound arguments and grouped declarations; split and parenthesized them.
clang-tidy and cppcheck now pass across all C files. Running the full project gate next.
- 2026-12-01T16:08:40Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/examples/example.c, capi/tests/smoke.c, docs/worker-notes/demand-f334b29bea944641abb6b59a10acf0d2.md.
Full gate passed C lint and C smoke (159 checks), then stopped at Go build because configured Go cache is read-only.
Final review: confirm only allowed C edits plus required worker note; gate ended before GATE GREEN.
