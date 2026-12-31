# Language coverage

Each language package calls every function of the C header. A function that a package does not call
has one line here with the language, the C function and the reason. The Kotlin and PHP tests read this table, and so does `tools/check_language_functions.py`.
A function that a language does not have yet, and that has no reason, is in
`tools/language_gaps/LANGUAGE.txt`; each list only becomes shorter. A language with no gap has no file.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

| Language | C function | Reason |
|---|---|---|

No Kotlin line is needed now: the Kotlin package calls each function of the header.

No PHP line is needed now: the PHP package calls each function of the header.

No Swift line is needed now: the Swift package calls each function of the header.
