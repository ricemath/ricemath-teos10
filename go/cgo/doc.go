// Package teos10cgo calls the Rust code of ricemath-teos10 through its C library
// (capi/include/ricemath_teos10.h), so a Go user gets the exact Rust results.
//
// The package needs cgo, a C compiler and the static library
// target/release/libricemath_teos10_capi.a; build it first with
// "cargo build --release -p ricemath-teos10-capi". With CGO_ENABLED=0 only this
// comment is built. The pure Go package teos10 is the default choice: it needs no
// C compiler and no Rust build.
//
// For each Rust function that the C header declares (38 C functions with their
// _f32 forms) the package has a function with the name and arguments of package
// teos10: the float64 form, and the float32 form with the suffix F32. The types
// are float64 or float32, not generic. Gibbs and GibbsIce take the derivative
// orders as uint32 first. Errors are the error types of package teos10:
// *teos10.InvalidInputError, *teos10.NoValueError and *teos10.NoConvergenceError.
// A C status of null pointer, panic or unknown error gives an error that names
// the status. Each call has its own error record, so calls are safe for
// concurrent use.
//
// Functions that only the pure Go package has: every Rust function without a C
// function, for example Sigma1 to Sigma4, Enthalpy, InternalEnergy, Kappa,
// AlphaOnBeta, SpecvolAnomStandard, DynamicEnthalpy, SaFromRho, CtMaxdensity, the
// entropy and derivative functions of the conservative module, the freezing
// derivatives and melting functions, the ice functions other than RhoIce and
// GibbsIce, TurnerAngle, StabilityRatio, TurnerProfile and Grav.
//
// This package is for tests in a clone of this repository. Its files have the build
// tag ricemath_capi. Build the C library first ("cargo build --release" of the capi
// crate, as tools/gate.sh does). Then run "go test -tags ricemath_capi ./cgo/..." in
// go/. It does not work from the module cache.
package teos10cgo
