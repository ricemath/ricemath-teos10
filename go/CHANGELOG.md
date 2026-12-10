# Changelog

All notable changes to this module are in this file. The form follows https://keepachangelog.com/en/1.1.0/.

Each release is the git tag `go/v<version>`.

## [0.1.1]

### Added

- First Go release.
- Every public function of the Rust crate, as listed in the Functions section of [README.md](README.md): Gibbs, density, potential temperature, salinity, energy, ice, Conservative Temperature, freezing, melting, stability, profiles and gravity.
- The error types `InvalidInputError`, `NoValueError` and `NoConvergenceError`, and their sentinels.
- The optional cgo package in `cgo/`.
