package teos10

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type swCase struct {
	plain func(sa, t, p float64) (float64, error)
	u     func(sa, t, p Measured[float64]) (Uncertain[float64], error)
	prop  func(v, s []float64, r [][]float64) (Uncertain[float64], error)
}

var swCases = map[string]swCase{
	"rho_t":                     {RhoT[float64], RhoTU[float64], RhoTPropagate[float64]},
	"specvol_t":                 {SpecvolT[float64], SpecvolTU[float64], SpecvolTPropagate[float64]},
	"alpha_wrt_t":               {AlphaWrtT[float64], AlphaWrtTU[float64], AlphaWrtTPropagate[float64]},
	"beta_const_t":              {BetaConstT[float64], BetaConstTU[float64], BetaConstTPropagate[float64]},
	"kappa_t":                   {KappaT[float64], KappaTU[float64], KappaTPropagate[float64]},
	"kappa_const_t":             {KappaConstT[float64], KappaConstTU[float64], KappaConstTPropagate[float64]},
	"sound_speed_t":             {SoundSpeedT[float64], SoundSpeedTU[float64], SoundSpeedTPropagate[float64]},
	"entropy_t":                 {EntropyT[float64], EntropyTU[float64], EntropyTPropagate[float64]},
	"enthalpy_t":                {EnthalpyT[float64], EnthalpyTU[float64], EnthalpyTPropagate[float64]},
	"internal_energy_t":         {InternalEnergyT[float64], InternalEnergyTU[float64], InternalEnergyTPropagate[float64]},
	"cp_t":                      {CpT[float64], CpTU[float64], CpTPropagate[float64]},
	"chem_potential_water_t":    {ChemPotentialWaterT[float64], ChemPotentialWaterTU[float64], ChemPotentialWaterTPropagate[float64]},
	"chem_potential_relative_t": {ChemPotentialRelativeT[float64], ChemPotentialRelativeTU[float64], ChemPotentialRelativeTPropagate[float64]},
	"dilution_coefficient_t":    {DilutionCoefficientT[float64], DilutionCoefficientTU[float64], DilutionCoefficientTPropagate[float64]},
}

func referenceRows(t *testing.T) [][]string {
	t.Helper()
	b, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for i, line := range strings.Split(strings.TrimSpace(string(b)), "\n") {
		if i >= 2 {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

func nums(t *testing.T, f []string) []float64 {
	t.Helper()
	o := make([]float64, len(f))
	for i, s := range f {
		v, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		o[i] = v
	}
	return o
}

// The seawater rows of the reference table: value and gradient, same rule as tests/uncertain.rs.
func TestUncertainSeawaterReferenceRows(t *testing.T) {
	count := 0
	for _, f := range referenceRows(t) {
		name, ok := strings.CutPrefix(f[0], "sw:")
		if !ok {
			continue
		}
		c, ok := swCases[name]
		if !ok {
			t.Fatalf("unknown function %s", name)
		}
		x := nums(t, f[1:])
		r, err := c.prop(x[:3], []float64{0, 0, 0}, nil)
		if err != nil {
			t.Fatalf("%v: %v", f, err)
		}
		if math.Abs(r.Value-x[3]) > 1e-9*math.Abs(x[3]) {
			t.Errorf("%v: value %v", f, r.Value)
		}
		scale := 0.0
		for _, w := range x[4:7] {
			scale = math.Max(scale, math.Abs(w))
		}
		for i, w := range x[4:7] {
			if math.Abs(r.Gradient[i]-w) > 1e-9*math.Abs(w)+1e-11*scale {
				t.Errorf("%v: d%d %v against %v", f, i, r.Gradient[i], w)
			}
		}
		count++
	}
	if count != 14*5 {
		t.Fatalf("rows %d", count)
	}
}

func TestUncertainSeawaterNominalBitsAndExact(t *testing.T) {
	for name, c := range swCases {
		want, err := c.plain(35, 10, 1000)
		if err != nil {
			t.Fatal(name, err)
		}
		exact, err := c.u(Exact(35.0), Exact(10.0), Exact(1000.0))
		if err != nil || exact.StdDev != 0 || math.Float64bits(exact.Value) != math.Float64bits(want) {
			t.Errorf("%s exact: %v %v", name, exact, err)
		}
		m, err := c.u(Measured[float64]{35, 0.01}, Measured[float64]{10, 0.02}, Measured[float64]{1000, 1})
		if err != nil || !(m.StdDev > 0) || math.Float64bits(m.Value) != math.Float64bits(want) {
			t.Errorf("%s measured: %v %v", name, m, err)
		}
		p, err := c.prop([]float64{35, 10, 1000}, []float64{0.01, 0.02, 1}, nil)
		if err != nil || p.StdDev != m.StdDev {
			t.Errorf("%s propagate: %v %v", name, p.StdDev, err)
		}
	}
}

func TestUncertainSeawaterErrorsAndWarnings(t *testing.T) {
	_, err := RhoTU(Measured[float64]{-1, 0}, Exact(10.0), Exact(0.0))
	var bad *InvalidInputError
	if !errors.As(err, &bad) || bad.Name != "sa" {
		t.Errorf("plain error not visible: %v", err)
	}
	var pe *PlainError
	if !errors.As(err, &pe) {
		t.Errorf("not a PlainError: %v", err)
	}
	// sa = 0 with an sa std_dev: the slope is infinite.
	_, err = RhoTU(Measured[float64]{0, 0.1}, Exact(10.0), Exact(0.0))
	var un *UnavailableError
	if !errors.As(err, &un) {
		t.Errorf("want unavailable: %v", err)
	}
	// sa = 0 exact: allowed.
	if _, err = RhoTU(Exact(0.0), Exact(10.0), Measured[float64]{100, 1}); err != nil {
		t.Error(err)
	}
	// warning when value - 2 std_dev is below 0
	r, err := RhoTU(Measured[float64]{1, 0.6}, Exact(10.0), Exact(100.0))
	if err != nil || r.Warning == nil || r.Warning.String() != "near_limit: sa" {
		t.Errorf("warning: %v %v", r, err)
	}
	// bad std_dev and bad correlation
	var sd *BadStdDevError
	if _, err = RhoTPropagate([]float64{35, 10, 1000}, []float64{-1, 0, 0}, nil); !errors.As(err, &sd) {
		t.Error(err)
	}
	var bc *BadCorrelationError
	rr := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 2}}
	if _, err = RhoTPropagate([]float64{35, 10, 1000}, []float64{1, 0, 0}, rr); !errors.As(err, &bc) {
		t.Error(err)
	}
	// a linked pair of inputs changes the deviation
	ind := mustAny(RhoTPropagate([]float64{35, 10, 1000}, []float64{0.1, 0.1, 10}, nil))
	cor := mustAny(RhoTPropagate([]float64{35, 10, 1000}, []float64{0.1, 0.1, 10}, [][]float64{{1, 0, 1}, {0, 1, 0}, {1, 0, 1}}))
	if ind.StdDev == cor.StdDev {
		t.Error("correlation has no effect")
	}
}

// The standalone copy of the reference table equals the original byte for byte.
func TestUncertainReferenceCopyEqualsOriginal(t *testing.T) {
	orig := repoFile(t, "tests/data/uncertain_reference.tsv")
	cp, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil || !bytes.Equal(orig, cp) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv", err)
	}
}
