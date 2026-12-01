# TEOS10-SALINITY

Implement the four salinity conversions in `src/salinity.rs` from the module doc: `UPS * sp`, `sr / UPS`, `UPS * sp + delta_sa`, `(sa - delta_sa) / UPS`, with input checks first and `Error::NoValue` when the result would be negative.

Write `tests/salinity.rs` (fixture replay counts plus route P) and set `status: implemented` in `spec/salinity.yaml`. No other files. Then `tools/gate.sh`.

Tried: read the stub, `spec/salinity.yaml`, `error.rs`, `constants.rs`, the replay helper, and the salinity rows of `values.tsv` (counts 7/2, 7/2, 15/3, 12/3). Next: write the test and the functions.
Wrote `src/salinity.rs`, `tests/salinity.rs`, and set the spec status. Next: `cargo test --test salinity` and clippy.
