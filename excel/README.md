# Excel Office add-in

The Office.js add-in registers worksheet functions in the `TEOS10` namespace.
See the [Excel guide](../docs/excel.md) for installation, units, examples and errors.

| Function                 | Inputs                                                                              | Result                            |
| ------------------------ | ----------------------------------------------------------------------------------- | --------------------------------- |
| `TEOS10.INTERNAL_ENERGY` | Absolute Salinity (g/kg), Conservative Temperature (degrees C), sea pressure (dbar) | Specific internal energy (J/kg)   |
| `TEOS10.KAPPA`           | Absolute Salinity (g/kg), Conservative Temperature (degrees C), sea pressure (dbar) | Isentropic compressibility (1/Pa) |

Both functions use the same temperature conversion and Gibbs route as the core
library. `tests/language_gaps.test.ts` replays their generated reference rows from
`tests/data/ct_props2.tsv`, including errors, pure water and high pressure.

Their `_u` and `_propagate` forms cannot be composed from the existing measured
calls: the WebAssembly uncertainty dispatcher has no CT entry for these properties,
and converting to a measured temperature loses its correlations with salinity and
pressure. Existing `_U` functions return rows of value, standard deviation and note.

C bulk function identifiers and the input/output count utilities are not exposed
by the WebAssembly interface used here. C bulk statistics size, call and merge
utilities require native record layouts, mutable pointer fields or exact uint64
counters; worksheet cell values and ranges do not carry those C records. The
[coverage table](../docs/language-coverage.md) records each excluded C function.
