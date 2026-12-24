package teos10

import (
	"fmt"
	"math"
	"strings"
	"testing"

)

// docsPlainAndUncertain runs the two calls shown in docs/go.md.
func docsPlainAndUncertain() (float64, Uncertain[float64], error) {
	plain, err := Rho[float64](35.0, 10.0, 1000.0)
	if err != nil {
		return 0, Uncertain[float64]{}, err
	}
	sa, _ := NewMeasured(35.0, 0.02)
	ct, _ := NewMeasured(10.0, 0.01)
	p, _ := NewMeasured(1000.0, 1.0)
	u, err := RhoU(sa, ct, p)
	return plain, u, err
}

func TestDocsUncertainExampleKeepsNominalBits(t *testing.T) {
	plain, u, err := docsPlainAndUncertain()
	if err != nil || u.Err != nil {
		t.Fatalf("errors: %v %v", err, u.Err)
	}
	if math.Float64bits(plain) != math.Float64bits(u.Value) {
		t.Errorf("nominal bits differ: %v vs %v", plain, u.Value)
	}
	if len(u.Gradient) != 3 || !(u.StdDev > 0) {
		t.Errorf("gradient %v std_dev %v", u.Gradient, u.StdDev)
	}
}

func TestDocsGoUncertaintySectionMatchesExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	plain, u, _ := docsPlainAndUncertain()
	for _, want := range []string{
		"v, err := Rho[float64](35.0, 10.0, 1000.0)",
		"u, err := RhoU(sa, ct, p)",
		"plain calls do not change",
		fmt.Sprintf("plain: %.10g", plain),
		fmt.Sprintf("value: %.10g", u.Value),
		fmt.Sprintf("std_dev: %.4g", u.StdDev),
	} {
		if !strings.Contains(doc, want) {
			t.Errorf("docs/go.md lacks %q", want)
		}
	}
}
