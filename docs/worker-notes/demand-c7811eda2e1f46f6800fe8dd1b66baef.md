# TEOS10-SALINITY

Implement the four salinity conversions in `src/salinity.rs` from the module doc: `UPS * sp`, `sr / UPS`, `UPS * sp + delta_sa`, `(sa - delta_sa) / UPS`, with input checks first and `Error::NoValue` when the result would be negative.

Write `tests/salinity.rs` (fixture replay counts plus route P) and set `status: implemented` in `spec/salinity.yaml`. No other files. Then `tools/gate.sh`.

Tried: read the stub, `spec/salinity.yaml`, `error.rs`, `constants.rs`, the replay helper, and the salinity rows of `values.tsv` (counts 7/2, 7/2, 15/3, 12/3). Next: write the test and the functions.
Wrote `src/salinity.rs`, `tests/salinity.rs`, and set the spec status. Next: `cargo test --test salinity` and clippy.
Replay and route P passed except an extra check that `sr_from_sp(-0.0)` is `+0`. IEEE multiplication keeps the sign, so that check now expects `-0`. Clippy `-D warnings` passed. Next: doctests, no-default-features, then `tools/gate.sh`.
Doctests and `--no-default-features` passed. `tools/gate.sh` exited 0 and its last line is `GATE GREEN`. No fixture row failed. Done.
- 2026-12-01T07:01:27Z launcher: no commit for 60 s; 541 s elapsed. Files changed so far: docs/worker-notes/demand-c7811eda2e1f46f6800fe8dd1b66baef.md, spec/salinity.yaml, src/salinity.rs, tests/salinity.rs.
