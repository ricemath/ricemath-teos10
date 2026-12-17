// Geostrophy oracle rows and input checks follow tests/geostrophy.rs.
package teos10

import (
	"errors"
	"io/fs"
	"math"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// Given the oracle profile, when height and Montgomery are integrated, then both match the mpmath columns.
func TestGeoStrfProfileMatchesOracle(t *testing.T) {
	pRef, table := geoOracle(t)
	data := table["geo_strf_dyn_height_trapz"]
	if len(data) < 2 {
		t.Fatal("profile needs two levels")
	}
	sa, ct, p := geoColumn(data, 0), geoColumn(data, 1), geoColumn(data, 2)
	height, montgomery := make([]float64, len(sa)), make([]float64, len(sa))
	if err := GeoStrfDynHeightTrapz(sa, ct, p, pRef, height); err != nil {
		t.Fatal(err)
	}
	if err := GeoStrfMontgomeryTrapz(sa, ct, p, pRef, montgomery); err != nil {
		t.Fatal(err)
	}
	for i, row := range data {
		geoNear(t, height[i], row[3], 1e-9)
		geoNear(t, montgomery[i], row[4], 1e-9)
	}
	geoStrfFloat32Runs(t, data, pRef)
}

// Given a reference pressure on an end level, when height is integrated, then that level is zero.
func TestGeoStrfReferenceLevelIsZero(t *testing.T) {
	_, table := geoOracle(t)
	data := table["geo_strf_dyn_height_trapz"]
	sa, ct, p := geoColumn(data, 0), geoColumn(data, 1), geoColumn(data, 2)
	for _, ref := range []int{0, len(p) - 1} {
		out := make([]float64, len(sa))
		if err := GeoStrfDynHeightTrapz(sa, ct, p, p[ref], out); err != nil {
			t.Fatal(err)
		}
		if math.Abs(out[ref]) > 1e-8 {
			t.Fatalf("level %d height %e, want about 0", ref, out[ref])
		}
	}
}

// Given bad profiles, when integrated, then the named argument is rejected.
func TestGeoStrfRejectsBadInput(t *testing.T) {
	out := []float64{0, 0}
	ct := []float64{5, 5}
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
	_, table := geoOracle(t)
	rows := table["coriolis"]
	if len(rows) == 0 {
		t.Fatal("no coriolis rows")
	}
	for _, row := range rows {
		got, err := Coriolis[float64](row[0])
		if err != nil {
			t.Fatal(err)
		}
		geoNear(t, got, row[1], 1e-14)
		v, err := GeostrophicVelocity[float64](1, 3, 5e4, row[0])
		if err != nil {
			t.Fatal(err)
		}
		geoNear(t, v, 2/(row[1]*5e4), 1e-14)
		got32, err := Coriolis[float32](float32(row[0]))
		if err != nil {
			t.Fatal(err)
		}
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

// Given the public Rust geostrophy and frazil modules, when their names are compared, then each has a Go function.
func TestGeostrophyAndFrazilRustNamesHaveGoFunctions(t *testing.T) {
	ports := map[string]any{
		"coriolis": Coriolis[float64], "geo_strf_dyn_height_trapz": GeoStrfDynHeightTrapz[float64],
		"geo_strf_montgomery_trapz": GeoStrfMontgomeryTrapz[float64], "geostrophic_velocity": GeostrophicVelocity[float64],
		"frazil_ratios_adiabatic": FrazilRatiosAdiabatic[float64], "frazil_properties": FrazilProperties[float64],
		"frazil_properties_potential": FrazilPropertiesPotential[float64],
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	names := map[string]bool{}
	for _, module := range []string{"geostrophy", "frazil"} {
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			names[match[1]] = true
			if ports[match[1]] == nil {
				t.Errorf("Rust function %s has no Go port", match[1])
			}
		}
	}
	if len(names) != len(ports) {
		t.Fatalf("Rust=%d Go=%d", len(names), len(ports))
	}
}

func geoStrfFloat32Runs(t *testing.T, data [][]float64, pRef float64) {
	t.Helper()
	sa, ct, p := geoColumn32(data, 0), geoColumn32(data, 1), geoColumn32(data, 2)
	out := make([]float32, len(sa))
	if err := GeoStrfDynHeightTrapz(sa, ct, p, float32(pRef), out); err != nil {
		t.Fatal(err)
	}
	for _, v := range out {
		if !isFinite(v) {
			t.Fatalf("nonfinite height %v", v)
		}
	}
	if err := GeoStrfMontgomeryTrapz(sa, ct, p, float32(pRef), out); err != nil {
		t.Fatal(err)
	}
}

func geoOracle(t *testing.T) (float64, map[string][][]float64) {
	t.Helper()
	text := string(repoFile(t, "tests/data/geo_frazil.tsv"))
	pRef, ok := 0.0, false
	table := map[string][][]float64{}
	for _, line := range strings.Split(text, "\n") {
		if line == "" {
			continue
		}
		if strings.HasPrefix(line, "#") {
			_, rest, found := strings.Cut(line, "p_ref ")
			if !found {
				continue
			}
			v, err := strconv.ParseFloat(strings.TrimSpace(rest), 64)
			if err != nil {
				t.Fatal(err)
			}
			pRef, ok = v, true
			continue
		}
		name, rest, found := strings.Cut(line, "\t")
		if !found {
			t.Fatalf("bad row %q", line)
		}
		fields := strings.Split(rest, "\t")
		row := make([]float64, len(fields))
		for i, field := range fields {
			v, err := strconv.ParseFloat(field, 64)
			if err != nil {
				t.Fatal(err)
			}
			row[i] = v
		}
		table[name] = append(table[name], row)
	}
	if !ok {
		t.Fatal("p_ref missing")
	}
	return pRef, table
}

func geoColumn(rows [][]float64, i int) []float64 {
	out := make([]float64, len(rows))
	for j, row := range rows {
		out[j] = row[i]
	}
	return out
}

func geoColumn32(rows [][]float64, i int) []float32 {
	out := make([]float32, len(rows))
	for j, row := range rows {
		out[j] = float32(row[i])
	}
	return out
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
