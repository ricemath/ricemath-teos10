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
	pRef, table := geoTable(t)
	data := table["geo_strf_dyn_height_trapz"]
	sa, ct, p := geoCol[float64](data, 0), geoCol[float64](data, 1), geoCol[float64](data, 2)
	height, mont := make([]float64, len(sa)), make([]float64, len(sa))
	must(t, GeoStrfDynHeightTrapz(sa, ct, p, pRef, height))
	must(t, GeoStrfMontgomeryTrapz(sa, ct, p, pRef, mont))
	for i, row := range data {
		geoNear(t, height[i], row[3], 1e-9)
		geoNear(t, mont[i], row[4], 1e-9)
	}
	for _, ref := range []int{0, len(p) - 1} {
		out := make([]float64, len(sa))
		must(t, GeoStrfDynHeightTrapz(sa, ct, p, p[ref], out))
		if math.Abs(out[ref]) > 1e-8 {
			t.Fatalf("level %d height %e", ref, out[ref])
		}
	}
	out32 := make([]float32, len(sa))
	sa32, ct32, p32 := geoCol[float32](data, 0), geoCol[float32](data, 1), geoCol[float32](data, 2)
	must(t, GeoStrfDynHeightTrapz(sa32, ct32, p32, float32(pRef), out32))
	for _, v := range out32 {
		if !isFinite(v) {
			t.Fatalf("nonfinite height %v", v)
		}
	}
	must(t, GeoStrfMontgomeryTrapz(sa32, ct32, p32, float32(pRef), out32))
}

// Given bad profiles, when integrated, then the named argument is rejected.
func TestGeoStrfRejectsBadInput(t *testing.T) {
	out, ct := []float64{0, 0}, []float64{5, 5}
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35}, ct, []float64{0, 10}, 0, out), "sa", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, []float64{5}, []float64{0, 10}, 0, out), "ct", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, []float64{10, 10}, 10, out), "p", "must be strictly increasing")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, []float64{0, 10}, 11, out), "p_ref", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, []float64{0, 10}, -1, out), "p_ref", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{35, 35}, ct, []float64{0, 10}, 0, []float64{0}), "out", "")
	geoInvalid(t, GeoStrfDynHeightTrapz([]float64{-1, 35}, ct, []float64{0, 10}, 0, out), "sa", "")
}

// Given latitudes from the oracle, when f and velocity are computed, then they match mpmath.
func TestCoriolisAndGeostrophicVelocityMatchOracle(t *testing.T) {
	_, table := geoTable(t)
	rows := table["coriolis"]
	if len(rows) == 0 {
		t.Fatal("no coriolis rows")
	}
	for _, row := range rows {
		got, err := Coriolis[float64](row[0])
		must(t, err)
		geoNear(t, got, row[1], 1e-14)
		v, err := GeostrophicVelocity[float64](1, 3, 5e4, row[0])
		must(t, err)
		geoNear(t, v, 2/(row[1]*5e4), 1e-14)
		got32, err := Coriolis[float32](float32(row[0]))
		must(t, err)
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

func geoTable(t *testing.T) (float64, map[string][][]float64) {
	t.Helper()
	pRef := math.NaN()
	table := map[string][][]float64{}
	for line := range strings.SplitSeq(string(repoFile(t, "tests/data/geo_frazil.tsv")), "\n") {
		if line == "" {
			continue
		}
		if _, rest, found := strings.Cut(line, "p_ref "); found {
			pRef = geoNum(t, rest)
			continue
		}
		if strings.HasPrefix(line, "#") {
			continue
		}
		name, rest, found := strings.Cut(line, "\t")
		if !found {
			t.Fatalf("bad row %q", line)
		}
		fields := strings.Split(rest, "\t")
		row := make([]float64, len(fields))
		for i, field := range fields {
			row[i] = geoNum(t, field)
		}
		table[name] = append(table[name], row)
	}
	if math.IsNaN(pRef) || len(table["geo_strf_dyn_height_trapz"]) < 2 {
		t.Fatal("oracle rows missing")
	}
	return pRef, table
}

func geoNum(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(strings.TrimSpace(s), 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func geoCol[T Float](rows [][]float64, col int) []T {
	out := make([]T, len(rows))
	for i, row := range rows {
		out[i] = T(row[col])
	}
	return out
}

func must(t *testing.T, err error) {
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
