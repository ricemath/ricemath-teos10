package teos10

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

func readText(t *testing.T, path string) string {
	t.Helper()
	b, err := os.ReadFile(path) //nolint:gosec // Tests select repository files explicitly.
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func TestVersionAndModule(t *testing.T) {
	version := regexp.MustCompile(`(?m)^version = "([^"]+)"$`).FindStringSubmatch(readText(t, "../Cargo.toml"))
	if len(version) != 2 || version[1] != Version {
		t.Fatalf("Rust version %v differs from %s", version, Version)
	}
	if got := readText(t, "go.mod"); got != "module github.com/ricemath/ricemath-teos10-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %q", got)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestConstantsMatchTheRust(t *testing.T) {
	want := map[string]float64{"SSO": Sso, "UPS": Ups, "CP0": Cp0, "T0": T0, "P0": P0, "DBAR_TO_PA": DbarToPa}
	matches := regexp.MustCompile(`pub const (\w+): f64 = ([^;]+);`).FindAllStringSubmatch(readText(t, "../src/constants.rs"), -1)
	if len(matches) != len(want) {
		t.Fatalf("got %d Rust constants, want %d", len(matches), len(want))
	}
	for _, m := range matches {
		v, err := strconv.ParseFloat(strings.ReplaceAll(m[2], "_", ""), 64)
		got, ok := want[m[1]]
		if err != nil || !ok || math.Float64bits(v) != math.Float64bits(got) {
			t.Errorf("%s: Rust %v, Go %v, parse error %v", m[1], v, got, err)
		}
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "sa", Reason: "x"}
	noValue := &NoValueError{Reason: "r"}
	noConvergence := &NoConvergenceError{Reason: "r"}
	cases := []struct {
		err  error
		text string
	}{
		{invalid, "invalid input sa: x"},
		{noValue, "no value: r"},
		{noConvergence, "no convergence: r"},
	}
	sentinels := []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence}
	for i, tc := range cases {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text {
			t.Errorf("got %q, want %q", tc.err.Error(), tc.text)
		}
		for j, sentinel := range sentinels {
			if errors.Is(wrapped, sentinel) != (i == j) {
				t.Errorf("case %d sentinel %d", i, j)
			}
		}
	}
	var input *InvalidInputError
	var value *NoValueError
	var convergence *NoConvergenceError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &input) || *input != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &value) || *value != *noValue {
		t.Fatal("NoValueError fields lost")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", noConvergence), &convergence) || *convergence != *noConvergence {
		t.Fatal("NoConvergenceError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		path := "../tests/fixtures/" + name
		table, err := fixture.Read(path)
		if err != nil {
			t.Fatal(err)
		}
		lines := strings.Split(readText(t, path), "\n")
		for _, line := range lines {
			if !strings.HasPrefix(line, "#") {
				if !reflect.DeepEqual(table.Columns, strings.Split(line, "\t")) {
					t.Fatal("column names differ from header")
				}
				break
			}
		}
		if len(table.Rows) != 4134 || table.Col("function") != 0 || table.Col("absent") != -1 {
			t.Fatalf("bad table: %s", name)
		}
	}
	path := filepath.Join(t.TempDir(), "malformed.tsv")
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		if (err != nil) != (field == "bad") || ok != (field != "-" && field != "bad") {
			t.Fatalf("Float(%q): %v %v %v", field, v, ok, err)
		}
		if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
			t.Errorf("Float(%q) = %v", field, v)
		}
	}
	for _, sep := range []string{",", ";"} {
		v, err := fixture.Floats("1"+sep+"2", sep)
		if err != nil || !reflect.DeepEqual(v, []float64{1, 2}) {
			t.Fatalf("Floats: %v %v", v, err)
		}
	}
	if v, err := fixture.Floats("-", ","); err != nil || len(v) != 0 {
		t.Fatal("missing list must be empty")
	}
	if _, err := fixture.Floats("1,bad", ","); err == nil {
		t.Fatal("accepted invalid list")
	}
}
