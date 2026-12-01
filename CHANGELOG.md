# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the TEOS-10
  constants, and the crate-internal Newton iteration (no allocation).
- `gibbs` (the Gibbs function of seawater and its derivatives up to the second order), `pt_from_t`
  and `pt0_from_t`, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 34 functions; fixtures for all of them with an mpmath oracle,
  an independent mpmath route and the values of the gsw package; fixture, spec and lint checks in
  the gate.
