# Language coverage

Each language folder of this library should have each function of the C header. When a
function is not there, one of two things is true. It is on the list in
`tools/language_gaps/LANGUAGE.txt`, which means that it is not written yet and that the list only becomes
shorter. Or it has a row in the table below, with the technical reason that the language cannot
have it. The check `tools/check_language_functions.py` reads both and fails when a function has
neither. An empty table means that no language has a reason to leave a function out.

| language | function | reason |
| --- | --- | --- |
| excel-xll | call_stats | Requires caller-owned output/status buffers and a mutable native statistics record with pointer fields; worksheet arguments are cell values and ranges, without native record ownership. |
| excel-xll | stats_merge | Mutates a caller-owned native statistics record containing pointers to limit, histogram and group buffers; worksheet cells cannot supply that record or its ownership. |
| excel-xll | summary_merge | Mutates a caller-owned native summary record with exact uint64 counts and row indices; binary64 worksheet cells cannot preserve all uint64 values or pass a mutable C record. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. Names with the same first word
(the part before the first `_`) are on one line, sorted and separated by one space.
A language with no gap has no file.

After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version
of the base (when the base does not have the file, `git rm` it), then run
`python3 -I tools/check_language_functions.py --write`. Never join both sides: this
brings back lines of finished functions.
