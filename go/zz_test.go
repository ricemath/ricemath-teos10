package teos10

import (
	"fmt"
	"testing"
)

func TestZZ(t *testing.T) {
	p, u, _ := docsPlainAndUncertain()
	fmt.Printf("plain: %.10g\nvalue: %.10g\nstd_dev: %.4g\n%v\n", p, u.Value, u.StdDev, u.Gradient)
}
