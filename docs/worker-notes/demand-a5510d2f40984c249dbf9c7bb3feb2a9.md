I will read the repository instructions and plan, then inspect the authorized workflow and changelog files.
I will replace only the shared gate image digest occurrences and add the requested changelog line.
I will verify the diff and run focused checks for the workflow references without running the full gate.
The initial note path did not exist, so I created its docs/worker-notes directory and wrote the required plan.
The CI workflow contains the old shared image digest; I am checking all literal occurrences and changelog placement before editing.
The prerequisite Node suite passed 96 tests; the repository search has no old digest and the release workflow is unchanged.
Final diff check passed; the full tools/gate.sh was intentionally not run because this session forbids its 28-minute run.
