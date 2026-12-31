# Language coverage

Each language folder of this library should have each function of the C header, so that a user of any
language gets the same functions. When a language does not have a function, the reason is in the table
below. Functions that are not written yet are in `tools/language_gaps/LANGUAGE.txt`, one sorted list
for each language. A language with no gap has no file. Each list only becomes shorter.
`tools/check_language_functions.py` checks this page and the lists.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
The command only takes lines away that the sources prove.

| language | function | reason |
| --- | --- | --- |
