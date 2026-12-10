// Package teos10 calculates the thermodynamic properties of seawater and ice
// with the TEOS-10 equations. It is a port of the Rust crate ricemath-teos10
// of the same repository.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Units
//
// Absolute Salinity is in g/kg. Temperatures are in degrees C (ITS-90). Sea
// pressure is in dbar, which is absolute pressure minus 10.1325 dbar. Results
// use SI units. Pressure derivatives are per Pa.
//
// # Types
//
// Most functions are generic over [Float]. Float admits float32, float64 and
// named types that have one of them as underlying type. Choose the type
// explicitly, for example Rho[float64](35, 10, 1000). All floating arguments
// and results of one call have the same type.
//
// # Errors
//
// A function that can fail returns an error as its last result. Check the
// error before you use the result. The error types are [InvalidInputError],
// [NoValueError] and [NoConvergenceError]. The sentinels [ErrInvalidInput],
// [ErrNoValue] and [ErrNoConvergence] work with errors.Is. Use errors.As to
// read the fields of an error.
//
// # Examples
//
// The examples in this package show how to call the functions and how to
// read an error. See also the guide
// https://github.com/ricemath/ricemath-teos10/blob/HEAD/docs/go.md.
package teos10
