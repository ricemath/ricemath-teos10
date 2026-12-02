Inspect the existing Go energy, ice and solver patch.
Reduce added lines to the required 400-line budget using shared helpers and table-driven tests.
Preserve numerical operations and fixture coverage; run focused tests and the project gate.
Baseline has 739 Go lines; started shared validation helpers, preserving validation before evaluation.
Baseline race tests passed. Consolidating ice-property dispatch and replay tests to meet the hard 400-line cap.
Reduced patch passes race tests and all fixture tables; shortening property dispatch and removing duplicate replay bookkeeping.
Go lint reports zero issues; consolidating final shared energy formulas and ice root helper before the full gate.
Patch is below 400 lines including notes; all numeric fixture replays retained, Rust property ports omitted under the packet exception.
Omitted property ports: energy::{heat_capacity_is_positive_and_entropy_rises,enthalpy_minus_internal_energy_is_pressure_work,reference_state_is_near_zero,f32_agrees_with_f64,checks_come_first}; ice::{derivatives_agree_with_differences,thermodynamic_signs_and_density,f32_agrees_with_f64,checks_come_first}; ice_props::{signs_and_identities,f32_is_near_f64_and_checks_come_first}; ice_props2::thermodynamic_identities_and_round_trips.
Gate passed Rust, C, Python and WebAssembly checks; staticcheck could not write its cache. Rerunning with XDG_CACHE_HOME under /tmp.
Finished: focused race tests passed; full tools/gate.sh exited 0 with GATE GREEN using /tmp caches; 398 total added lines including these notes.
