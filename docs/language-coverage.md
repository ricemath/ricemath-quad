# Language coverage

Each language package calls every function of the C header. A function that a package does not call
has one line here with the language, the C function and the reason. The Kotlin and PHP tests read this table, and so does `tools/check_language_functions.py`.
A function that a language does not have yet, and that has no reason, is in `tools/language_gaps.txt`; that list only becomes shorter.

| Language | C function | Reason |
|---|---|---|

No Kotlin line is needed now: the Kotlin package calls each function of the header.

No PHP line is needed now: the PHP package calls each function of the header.

No Swift line is needed now: the Swift package calls each function of the header.
