# Language coverage

Each language folder of this library should have each function of the C header. When a
function is not there, one of two things is true. It is on the list in
`tools/language_gaps/LANGUAGE.txt`, which means that it is not written yet and that the list only becomes
shorter. Or it has a row in the table below, with the technical reason that the language cannot
have it. The check `tools/check_language_functions.py` reads both and fails when a function has
neither. An empty table means that no language has a reason to leave a function out.

| language | function | reason |
| --- | --- | --- |
| excel | call_stats | Office.js worksheet functions accept cell values and ranges; they cannot pass the mutable C bulk statistics record with pointer fields. |
| excel | function_id | The Office.js wrapper dispatches by function name; C bulk function identifiers are not exposed by its WebAssembly interface. |
| excel | input_count | This C utility takes a C bulk function identifier, which the Office.js WebAssembly interface does not expose. |
| excel | internal_energy_propagate | The WebAssembly uncertainty dispatcher has no CT entry for this property; composing measured temperature results loses correlations with salinity and pressure. |
| excel | internal_energy_u | The WebAssembly uncertainty dispatcher has no CT entry for this property; composing measured temperature results loses correlations with salinity and pressure. |
| excel | kappa_propagate | The WebAssembly uncertainty dispatcher has no CT entry for this property; composing measured temperature results loses correlations with salinity and pressure. |
| excel | kappa_u | The WebAssembly uncertainty dispatcher has no CT entry for this property; composing measured temperature results loses correlations with salinity and pressure. |
| excel | output_count | This C utility takes a C bulk function identifier, which the Office.js WebAssembly interface does not expose. |
| excel | stats_merge | This mutates a native C statistics record containing pointers; worksheet arguments are values and ranges, without C pointers or mutable records. |
| excel | stats_size | This reports the byte size of a native C statistics record; worksheet cells have no native C record layout. |
| excel | summary_merge | This mutates a native C summary record with uint64 counters and row indices; the worksheet interface has only double precision values and no mutable C records. |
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
