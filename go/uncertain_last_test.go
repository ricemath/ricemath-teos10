package teos10

import (
	"errors"
	"math"
	"testing"
)

// The last six uncertain forms: gradients against central differences, with a correlated case
// (fdCheck), the value bits, the sa = 0 seam, the near_limit warning and the unavailable angle.
func TestUncertainLastGradients(t *testing.T) {
	pair := []float64{35, 1000}
	st := []float64{1e-4, 1e-2}
	fdCheck(t, "t_freezing", func(v []float64) (float64, error) { return TFreezing(v[0], v[1]) }, TFreezingPropagate[float64], pair, st)
	fdCheck(t, "t_freezing_dsa", func(v []float64) (float64, error) { return TFreezingDsa(v[0], v[1]) }, TFreezingDsaPropagate[float64], pair, st)
	fdCheck(t, "t_freezing_dp", func(v []float64) (float64, error) { return TFreezingDp(v[0], v[1]) }, TFreezingDpPropagate[float64], pair, st)
	fdCheck(t, "t_freezing_air", func(v []float64) (float64, error) { return TFreezingAir(v[0], v[1], v[2]) }, TFreezingAirPropagate[float64], []float64{35, 1000, 0.5}, []float64{1e-4, 1e-2, 1e-4})
	six := []float64{34.5, 10, 100, 34.7, 9, 200}
	s6 := []float64{1e-4, 1e-3, 1e-2, 1e-4, 1e-3, 1e-2}
	fdCheck(t, "turner_angle", func(v []float64) (float64, error) { return TurnerAngle(v[0], v[1], v[2], v[3], v[4], v[5]) }, TurnerAnglePropagate[float64], six, s6)
	fdCheck(t, "stability_ratio", func(v []float64) (float64, error) { return StabilityRatio(v[0], v[1], v[2], v[3], v[4], v[5]) }, StabilityRatioPropagate[float64], six, s6)
}

func TestUncertainLastUForms(t *testing.T) {
	m := func(v, u float64) Measured[float64] { return Measured[float64]{v, u} }
	bits := func(name string, o Uncertain[float64], err error, want float64) {
		t.Helper()
		if err != nil || math.Float64bits(o.Value) != math.Float64bits(want) || !(o.StdDev > 0) {
			t.Errorf("%s: %v %v", name, o, err)
		}
	}
	w := mustAny(TFreezing(35.0, 500.0))
	o, err := TFreezingU(m(35, 0.01), m(500, 1))
	bits("t_freezing", o, err, w)
	w = mustAny(TFreezingDsa(35.0, 500.0))
	o, err = TFreezingDsaU(m(35, 0.01), m(500, 1))
	bits("t_freezing_dsa", o, err, w)
	w = mustAny(TFreezingDp(35.0, 500.0))
	o, err = TFreezingDpU(m(35, 0.01), m(500, 1))
	bits("t_freezing_dp", o, err, w)
	w = mustAny(TFreezingAir(35.0, 500.0, 0.5))
	o, err = TFreezingAirU(m(35, 0.01), m(500, 0), m(0.5, 0.1))
	bits("t_freezing_air", o, err, w)
	w = mustAny(TurnerAngle(34.5, 10.0, 100.0, 34.7, 9.0, 200.0))
	o, err = TurnerAngleU(m(34.5, 0.01), m(10, 0), m(100, 0), m(34.7, 0.01), m(9, 0), m(200, 0))
	bits("turner_angle", o, err, w)
	w = mustAny(StabilityRatio(34.5, 10.0, 100.0, 34.7, 9.0, 200.0))
	o, err = StabilityRatioU(m(34.5, 0.01), m(10, 0), m(100, 0), m(34.7, 0.01), m(9, 0), m(200, 0))
	bits("stability_ratio", o, err, w)

	// exact inputs: std_dev 0
	if e, eerr := TFreezingU(Exact(35.0), Exact(500.0)); eerr != nil || e.StdDev != 0 {
		t.Errorf("exact: %v %v", e, eerr)
	}
	// seam: the slope in sa is infinite at sa = 0
	var un *UnavailableError
	if _, serr := TFreezingU(m(0, 0.01), m(100, 0)); !errors.As(serr, &un) {
		t.Errorf("sa = 0: want unavailable, got %v", serr)
	}
	// near limit: saturation fraction close to 1
	a, err := TFreezingAirU(m(35, 0.01), m(500, 0), m(0.99, 0.1))
	if err != nil || a.Warning == nil || a.Warning.Input != "saturation_fraction" {
		t.Errorf("near_limit: %v %v", a, err)
	}
	// identical bottles: the angle has no direction, the output is unavailable
	if _, terr := TurnerAngleU(m(35, 0.01), m(10, 0.01), m(100, 0), m(35, 0.01), m(10, 0.01), m(200, 0)); terr == nil {
		t.Error("turner angle at the degenerate point: want an error")
	}
}
