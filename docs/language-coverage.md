# Language coverage

Each language folder of this library should have each function of the C header. When a
function is not there, one of two things is true. It is on the list in
`tools/language_gaps/LANGUAGE.txt`, which means that it is not written yet and that the list only becomes
shorter. Or it has a row in the table below, with the technical reason that the language cannot
have it. The check `tools/check_language_functions.py` reads both and fails when a function has
neither. An empty table means that no language has a reason to leave a function out.

| language | function | reason |
| --- | --- | --- |
| ada | call_stats | the C function runs a function by numeric id over caller-owned raw pointer columns and fills a struct that holds pointers; Ada has no such id table, and its packages call each function directly |
| ada | function_id | the C function maps a name string to a numeric id of the bulk dispatch table of the C library; Ada has no dispatch table, because each function is a package subprogram that the compiler links by name |
| ada | input_count | the C function reads the column count from the bulk dispatch table by id; Ada has no such table, and the parameter list of each subprogram states its inputs |
| ada | output_count | the C function reads the result count from the bulk dispatch table by id; Ada has no such table, and the result type of each subprogram states its outputs |
| ada | stats_merge | the C function merges two structs that hold caller-owned pointers to limit, histogram and group arrays, with a size field for ABI versions; Ada has no bulk statistics struct to merge |
| ada | stats_size | the C function gives the ABI size of the bulk statistics struct so that a caller built against an older header can set its size field; Ada has no such struct and no ABI versioning by size |
| ada | summary_merge | the C function merges two summary records of the bulk statistics of the C library; Ada has no bulk call and so no summary record to merge |
| cobol | adiabatic_lapse_rate_ice_u | the name is RM-ADIABATIC-LAPSE-RATE-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | alpha_on_beta_u | the name is RM-ALPHA-ON-BETA-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | alpha_wrt_t_ice_u | the name is RM-ALPHA-WRT-T-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | chem_potential_water_ice_u | the name is RM-CHEM-POTENTIAL-WATER-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | cp_ice_u | the name is RM-CP-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | ct_first_derivatives_u | the name is RM-CT-FIRST-DERIVATIVES-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | ct_first_derivatives_wrt_t_u | the name is RM-CT-FIRST-DERIVATIVES-WRT-T-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | ct_freezing_first_derivatives_u | the name is RM-CT-FREEZING-FIRST-DERIVATIVES-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | ct_from_enthalpy_u | the name is RM-CT-FROM-ENTHALPY-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | ct_from_entropy_u | the name is RM-CT-FROM-ENTROPY-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | ct_maxdensity_u | the name is RM-CT-MAXDENSITY-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | dynamic_enthalpy_u | the name is RM-DYNAMIC-ENTHALPY-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | enthalpy_ice_u | the name is RM-ENTHALPY-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | entropy_from_ct_u | the name is RM-ENTROPY-FROM-CT-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | entropy_from_pt_u | the name is RM-ENTROPY-FROM-PT-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | entropy_ice_u | the name is RM-ENTROPY-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | frazil_properties_potential_u | the name is RM-FRAZIL-PROPERTIES-POTENTIAL-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | frazil_properties_u | the name is RM-FRAZIL-PROPERTIES-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | frazil_ratios_adiabatic_u | the name is RM-FRAZIL-RATIOS-ADIABATIC-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | geostrophic_velocity_u | the name is RM-GEOSTROPHIC-VELOCITY-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | helmholtz_energy_ice_u | the name is RM-HELMHOLTZ-ENERGY-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | internal_energy_ice_u | the name is RM-INTERNAL-ENERGY-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | internal_energy_u | the name is RM-INTERNAL-ENERGY-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | kappa_ice_u | the name is RM-KAPPA-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | kappa_t_ice_u | the name is RM-KAPPA-T-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | latentheat_melting_u | the name is RM-LATENTHEAT-MELTING-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | melting_ice_into_seawater_u | the name is RM-MELTING-ICE-INTO-SEAWATER-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | pot_enthalpy_ice_freezing_u | the name is RM-POT-ENTHALPY-ICE-FREEZING-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | pressure_coefficient_ice_u | the name is RM-PRESSURE-COEFFICIENT-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | pressure_freezing_ct_u | the name is RM-PRESSURE-FREEZING-CT-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | pt0_from_t_ice_u | the name is RM-PT0-FROM-T-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | pt_first_derivatives_u | the name is RM-PT-FIRST-DERIVATIVES-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | pt_from_entropy_u | the name is RM-PT-FROM-ENTROPY-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | pt_from_t_ice_u | the name is RM-PT-FROM-T-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | sa_freezing_from_ct_u | the name is RM-SA-FREEZING-FROM-CT-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | sa_freezing_from_t_u | the name is RM-SA-FREEZING-FROM-T-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | sa_from_rho_u | the name is RM-SA-FROM-RHO-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | sound_speed_ice_u | the name is RM-SOUND-SPEED-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | specvol_anom_standard_u | the name is RM-SPECVOL-ANOM-STANDARD-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | specvol_ice_u | the name is RM-SPECVOL-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | t_freezing_dp_u | the name is RM-T-FREEZING-DP-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | t_freezing_dsa_u | the name is RM-T-FREEZING-DSA-U; it calls the array-based uncertainty interface with the same measured inputs and results |
| cobol | t_from_pt0_ice_u | the name is RM-T-FROM-PT0-ICE-U; it calls the array-based uncertainty interface with the same measured inputs and results |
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
