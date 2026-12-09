// Package teos10 provides TEOS-10 seawater thermodynamics, porting this
// repository's Rust crate ricemath-teos10. Absolute Salinity is in g/kg,
// temperatures are in degrees C (ITS-90), and sea pressure is in dbar
// (absolute pressure minus 10.1325 dbar). Results use SI units; pressure
// derivatives are per Pa.
package teos10

// Version is the library version.
const Version = "0.1.1"

// Float is a supported floating-point type, including named types.
type Float interface{ ~float32 | ~float64 }

const (
	// Sso is the Standard Ocean Reference Salinity, g/kg.
	Sso float64 = 35.165_04
	// Ups converts Practical Salinity to Reference Salinity, g/kg.
	Ups float64 = 1.004_715_428_571_428_6
	// Cp0 relates potential enthalpy to Conservative Temperature, J/(kg K).
	Cp0 float64 = 3_991.867_957_119_63
	// T0 is the Celsius zero point, K.
	T0 float64 = 273.15
	// P0 is the standard atmosphere, Pa.
	P0 float64 = 101_325.0
	// DbarToPa is the number of Pa per dbar.
	DbarToPa float64 = 1e4
)
