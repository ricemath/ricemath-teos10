package teos10_test

import (
	"errors"
	"fmt"
	"math"

	teos10 "ricemath.com/teos10"
)

func ExampleGibbs() {
	// docs:start
	v, err := teos10.Gibbs[float64](0, 0, 0, 0.0, -2.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("gibbs: %.10g J/kg\n", v)
	// docs:end

	// Output:
	// gibbs: 70.05995189 J/kg
}

func ExampleEntropyT() {
	v, err := teos10.EntropyT[float64](0.0, -2.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("entropy_t: %.10g J/(kg K)\n", v)
	// Output:
	// entropy_t: -31.18214695 J/(kg K)
}

func ExamplePtFromT() {
	v, err := teos10.PtFromT[float64](0.0, -2.0, 0.0, 1000.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("pt_from_t: %.10g degrees C\n", v)
	// Output:
	// pt_from_t: -2.054915882 degrees C
}

func ExampleRho() {
	v, err := teos10.Rho[float64](0.0, -1.5, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("rho: %.10g kg/m^3\n", v)
	// Output:
	// rho: 999.7270782 kg/m^3
}

func Example_errors() {
	// docs:start
	_, err := teos10.PtFromT(math.NaN(), 10.0, 1000.0, 0.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, teos10.ErrInvalidInput))
	var detail *teos10.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s\nreason: %s\n", detail.Name, detail.Reason)
		fmt.Printf("error: %v\n", err)
	}
	// docs:end

	// Output:
	// invalid input: true
	// field: sa
	// reason: must be finite and at least 0
	// error: invalid input sa: must be finite and at least 0
}

// ExampleTFreezingAir shows the freezing temperature of air-saturated standard seawater at the surface.
func ExampleTFreezingAir() {
	t, err := teos10.TFreezingAir(35.16504, 0.0, 1.0)
	fmt.Println(t, err)
	// Output: -1.9210143154412254 <nil>
}
