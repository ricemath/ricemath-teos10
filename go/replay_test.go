package teos10

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-teos10-rust/go/internal/fixture"
)

type (
	replayReport struct {
		rows, errorRows, xRows int
		worst                  float64
	}
	replayTesting interface {
		Helper()
		Errorf(string, ...any)
		Logf(string, ...any)
	}
)

func number(s string) float64 {
	v, _, e := fixture.Float(s)
	if e != nil {
		panic(e)
	}
	return v
}

// replay preserves the Rust helper's error matching, O bound k*eps*scale,
// X bound k*eps*scale+abs(x-o), NaN rejection and complete failure collection.
func replay[T Float](t replayTesting, name string, f func(string, []T) (T, error)) replayReport {
	t.Helper()
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	table, e := fixture.Read("../tests/fixtures/" + file)
	if e != nil {
		panic(e)
	}
	r := replayReport{}
	failures := []string{}
	for _, row := range table.Rows {
		if row[table.Col("function")] != name {
			continue
		}
		r.rows++
		a := make([]T, 0, 7)
		for i := 1; i <= 7; i++ {
			s := row[table.Col(fmt.Sprintf("a%d", i))]
			if s != "-" {
				a = append(a, fromF64[T](number(s)))
			}
		}
		v, err := f(row[table.Col("variant")], a)
		at := fmt.Sprintf("%s %s variant=%s args=%v", file, name, row[table.Col("variant")], a)
		want := row[table.Col("error")]
		if want != "-" {
			r.errorRows++
			var input *InvalidInputError
			ok := errors.Is(err, ErrNoValue)
			if n, found := strings.CutPrefix(want, "InvalidInput:"); found {
				ok = errors.As(err, &input) && input.Name == n
			}
			if !ok {
				failures = append(failures, fmt.Sprintf("%s: expected %s got %v", at, want, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: unexpected %v", at, err))
			continue
		}
		failures = append(failures, checkReplayValue[T](table, row, v, at, &r)...)
	}
	if r.rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: %+v", file, name, r)
	return r
}

func checkReplayValue[T Float](table *fixture.Table, row []string, v T, at string, r *replayReport) []string {
	failures := []string{}
	y, o := float64(v), number(row[table.Col("o")])
	unit := epsilon[T]() * number(row[table.Col("scale")])
	bound := number(row[table.Col("k")]) * unit
	delta := math.Abs(y - o)
	if unit > 0 {
		r.worst = math.Max(r.worst, delta/unit)
	}
	if !(delta <= bound) {
		failures = append(failures, fmt.Sprintf("%s: route O got %g oracle %g error %g bound %g", at, y, o, delta, bound))
	}
	if s := row[table.Col("x")]; s != "-" {
		r.xRows++
		x := number(s)
		if !(math.Abs(y-x) <= bound+math.Abs(x-o)) {
			failures = append(failures, fmt.Sprintf("%s: route X got %g gsw %g", at, y, x))
		}
	}
	return failures
}

func replay3[T Float](t replayTesting, name string, f func(T, T, T) (T, error)) replayReport {
	return replay(t, name, func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2]) })
}

func replayGibbs[T Float](t replayTesting, name string, f func(uint32, uint32, uint32, T, T, T) (T, error)) replayReport {
	return replay(t, name, func(v string, a []T) (T, error) {
		var s, nt, p uint32
		if _, e := fmt.Sscanf(v, "%d,%d,%d", &s, &nt, &p); e != nil {
			panic(e)
		}
		return f(s, nt, p, a[0], a[1], a[2])
	})
}

// Shape adapters let later rows pass function values directly without fixture logic.
func replay1[T Float](t replayTesting, n string, f func(T) (T, error)) replayReport {
	return replay(t, n, func(_ string, a []T) (T, error) { return f(a[0]) })
}

func replay2[T Float](t replayTesting, n string, f func(T, T) (T, error)) replayReport {
	return replay(t, n, func(_ string, a []T) (T, error) { return f(a[0], a[1]) })
}

func replay4[T Float](t replayTesting, n string, f func(T, T, T, T) (T, error)) replayReport {
	return replay(t, n, func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2], a[3]) })
}

func replay7[T Float](t replayTesting, n string, f func(T, T, T, T, T, T, T) (T, error)) replayReport {
	return replay(t, n, func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4], a[5], a[6]) })
}

func replayIce[T Float](t replayTesting, n string, f func(uint32, uint32, T, T) (T, error)) replayReport {
	return replay(t, n, func(v string, a []T) (T, error) {
		var nt, p uint32
		if _, e := fmt.Sscanf(v, "%d,%d", &nt, &p); e != nil {
			panic(e)
		}
		return f(nt, p, a[0], a[1])
	})
}
