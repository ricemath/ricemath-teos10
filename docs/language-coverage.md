# Language coverage

Each language folder of this library should have each function of the C header. When a
function is not there, one of two things is true. It is on the list in
`tools/language_gaps.txt`, which means that it is not written yet and that the list only becomes
shorter. Or it has a row in the table below, with the technical reason that the language cannot
have it. The check `tools/check_language_functions.py` reads both and fails when a function has
neither. An empty table means that no language has a reason to leave a function out.

| language | function | reason |
| --- | --- | --- |
