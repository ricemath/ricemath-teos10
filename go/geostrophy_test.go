// Geostrophy oracle rows and input checks follow tests/geostrophy.rs.
package teos10

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// Given the oracle profile, when height and Montgomery are integrated, then both match mpmath.
func TestGeoStrfProfileMatchesOracle(t *testing.T) {
	oracle := geoTable(t)
	pRef, data := oracle.pRef, oracle.rows["geo_strf_dyn_height_trapz"]
	sa, ct, p := geoCol[float64](data, 0), geoCol[float64](data, 1), geoCol[float64](data, 2)
	height, mont := make([]float64, len(sa)), make([]float64, len(sa))
	geoMust(t, GeoStrfDynHeightTrapz(sa, ct, p, pRef, height))
	geoMust(t, GeoStrfMontgomeryTrapz(sa, ct, p, pRef, mont))
	for i, row := range data {
		geoNear(t, height[i], row[3], 1e-9)
		geoNear(t, mont[i], row[4], 1e-9)
	}
	for _, ref := range []int{0, len(p) - 1} {
		out := make([]float64, len(sa))
		geoMust(t, GeoStrfDynHeightTrapz(sa, ct, p, p[ref], out))
		if math.Abs(out[ref]) > 1e-8 {
			t.Fatalf("level %d height %e", ref, out[ref])
		}
	}
	s32, c32, p32 := geoCol[float32](data, 0), geoCol[float32](data, 1), geoCol[float32](data, 2)
	o32 := make([]float32, len(s32))
	geoMust(t, GeoStrfDynHeightTrapz(s32, c32, p32, float32(pRef), o32))
	geoMust(t, GeoStrfMontgomeryTrapz(s32, c32, p32, float32(pRef), o32))
	for _, v := range o32 {
		if !isFinite(v) {
			t.Fatal(v)
		}
	}
}

// Given bad profiles, when integrated, then the named argument is rejected.
func TestGeoStrfRejectsBadInput(t *testing.T) {
	out, ct, p := []float64{0, 0}, []float64{5, 5}, []float64{0, 10}
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35}, ct, p, 0, out), "sa", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, []float64{5}, p, 0, out), "ct", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, []float64{10, 10}, 10, out), "p", "must be strictly increasing")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, p, 11, out), "p_ref", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, p, -1, out), "p_ref", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, p, 0, []float64{0}), "out", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{-1, 35}, ct, p, 0, out), "sa", "")
}

// Given latitudes from the oracle, when f and velocity are computed, then they match mpmath.
func TestCoriolisAndGeostrophicVelocityMatchOracle(t *testing.T) {
	for _, row := range geoTable(t).rows["coriolis"] {
		got, err := Coriolis[float64](row[0])
		geoMust(t, err)
		geoNear(t, got, row[1], 1e-14)
		v, err := GeostrophicVelocity[float64](1, 3, 5e4, row[0])
		geoMust(t, err)
		geoNear(t, v, 2/(row[1]*5e4), 1e-14)
		got32, err := Coriolis[float32](float32(row[0]))
		geoMust(t, err)
		geoNear(t, float64(got32), row[1], 1e-6)
	}
	_, err := Coriolis[float64](91)
	geoInvalid(t, err, "lat", "must be in [-90, 90]")
	_, err = GeostrophicVelocity[float64](0, 1, 1, 0)
	geoInvalid(t, err, "lat", "must not be 0")
	_, err = GeostrophicVelocity[float64](0, 1, 0, 10)
	geoInvalid(t, err, "distance", "")
	_, err = GeostrophicVelocity[float64](math.NaN(), 1, 1, 10)
	geoInvalid(t, err, "strf_a", "")
}

type geoRows struct {
	pRef float64
	rows map[string][][]float64
}

func geoTable(t *testing.T) geoRows {
	t.Helper()
	out := geoRows{pRef: math.NaN(), rows: map[string][][]float64{}}
	for line := range strings.SplitSeq(string(repoFile(t, "tests/data/geo_frazil.tsv")), "\n") {
		if _, rest, ok := strings.Cut(line, "p_ref "); ok {
			out.pRef = geoNum(t, rest)
			continue
		}
		name, rest, ok := strings.Cut(line, "\t")
		if !ok {
			continue
		}
		fields := strings.Split(rest, "\t")
		row := make([]float64, len(fields))
		for i, field := range fields {
			row[i] = geoNum(t, field)
		}
		out.rows[name] = append(out.rows[name], row)
	}
	if math.IsNaN(out.pRef) || len(out.rows["geo_strf_dyn_height_trapz"]) < 2 || len(out.rows["coriolis"]) == 0 {
		t.Fatal("oracle rows missing")
	}
	return out
}

func geoNum(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(strings.TrimSpace(s), 64)
	geoMust(t, err)
	return v
}

func geoCol[T Float](rows [][]float64, col int) []T {
	out := make([]T, len(rows))
	for i := range rows {
		out[i] = T(rows[i][col])
	}
	return out
}

func geoMust(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func geoNear(t *testing.T, got, want, rel float64) {
	t.Helper()
	if math.Abs(got-want) > rel*math.Max(math.Abs(want), 1e-12) {
		t.Fatalf("got %.16e want %.16e", got, want)
	}
}

func geoInvalid(t *testing.T, err error, name, reason string) {
	t.Helper()
	var detail *InvalidInputError
	if !errors.As(err, &detail) || detail.Name != name || (reason != "" && detail.Reason != reason) {
		t.Fatalf("want invalid %s %q, got %v", name, reason, err)
	}
}
