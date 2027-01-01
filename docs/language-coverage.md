# Language coverage

Each language folder of this library should have each function of the C header. When a
function is not there, one of two things is true. It is on the list in
`tools/language_gaps/LANGUAGE.txt`, which means that it is not written yet and that the list only becomes
shorter. Or it has a row in the table below, with the technical reason that the language cannot
have it. The check `tools/check_language_functions.py` reads both and fails when a function has
neither. An empty table means that no language has a reason to leave a function out.

| language | function | reason |
| --- | --- | --- |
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

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. Names with the same first word
(the part before the first `_`) are on one line, sorted and separated by one space.
A language with no gap has no file.

After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version
of the base (when the base does not have the file, `git rm` it), then run
`python3 -I tools/check_language_functions.py --write`. Never join both sides: this
brings back lines of finished functions.
