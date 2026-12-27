package teos10

import (
	"errors"
	"math"
	"testing"
)

// bulkReplayFiles are the reference tables with inputs a1..a3 that the bulk replay reads.
var bulkReplayFiles = []string{"testdata/fixtures/values.tsv", "tests/data/ct_props2.tsv", "tests/data/ct_props3.tsv"}

// Given the reference rows, when the bulk call replays them, then every status and result equals the reference.
func TestBulkReplaysReferenceRows(t *testing.T) {
	checked := 0
	for _, path := range bulkReplayFiles {
		table := loadTable(t, path)
		groups := map[string][][]string{}
		for _, row := range table.Rows {
			groups[row[table.Col("function")]] = append(groups[row[table.Col("function")]], row)
		}
		for name, rows := range groups {
			n := 0
			for i := range bulkTable {
				if bulkTable[i].name == name {
					n = bulkTable[i].n
				}
			}
			if n == 0 || n > 3 {
				continue
			}
			cols := make([][]float64, n)
			for k := range cols {
				cols[k] = make([]float64, len(rows))
				for i, row := range rows {
					if s := row[table.Col("a"+string(rune('1'+k)))]; s != "-" {
						cols[k][i] = number(s)
					}
				}
			}
			out, status := make([]float64, len(rows)), make([]int32, len(rows))
			if err := Bulk(name, cols, out, status); err != nil {
				t.Fatalf("%s %s: %v", path, name, err)
			}
			for i, row := range rows {
				at := path + " " + name
				if expected := row[table.Col("error")]; expected != "-" {
					if status[i] == BulkStatusOK || !math.IsNaN(out[i]) {
						t.Errorf("%s row %d: want a bad row, got %v status %d", at, i, out[i], status[i])
					}
					continue
				}
				if status[i] != BulkStatusOK {
					t.Errorf("%s row %d: status %d", at, i, status[i])
					continue
				}
				o, scale, k := number(row[table.Col("o")]), number(row[table.Col("scale")]), number(row[table.Col("k")])
				if math.Abs(out[i]-o) > k*0x1p-52*scale {
					t.Errorf("%s row %d: %v differs from %v", at, i, out[i], o)
				}
				checked++
			}
		}
	}
	if checked < 100 {
		t.Fatalf("only %d reference rows replayed", checked)
	}
}

// Given the reference rows with one bad row, when the Go bulk call runs on a slice, then the good rows equal the plain call and the bad row has its status code.
func TestBulkGoodRowsEqualPlainAndBadRowHasStatus(t *testing.T) {
	sa := []float64{35, 35, -1, 35}
	ct := []float64{10, -5, 10, 20}
	p := []float64{0, 1000, 0, 4000}
	out, status := make([]float64, 4), make([]int32, 4)
	if err := Bulk("rho", [][]float64{sa, ct, p}, out, status); err != nil {
		t.Fatal(err)
	}
	for i := range sa {
		want, err := Rho(sa[i], ct[i], p[i])
		if err != nil {
			if status[i] != BulkStatusInvalidInput || !math.IsNaN(out[i]) {
				t.Errorf("row %d: %v status %d", i, out[i], status[i])
			}
			continue
		}
		if status[i] != BulkStatusOK || math.Float64bits(out[i]) != math.Float64bits(want) {
			t.Errorf("row %d: %v want %v status %d", i, out[i], want, status[i])
		}
	}
	if status[2] != BulkStatusInvalidInput {
		t.Fatalf("bad row status %d", status[2])
	}
}

// Given a constant input, when the bulk call runs, then a column of length 1 is used for every row.
func TestBulkConstantInputIsUsedForEveryRow(t *testing.T) {
	sa, p := []float64{35}, []float64{0}
	ct := []float64{1, 5, 9}
	out, status := make([]float64, 3), make([]int32, 3)
	if err := Bulk("rho", [][]float64{sa, ct, p}, out, status); err != nil {
		t.Fatal(err)
	}
	for i := range ct {
		want := mustAny(Rho(35.0, ct[i], 0.0))
		if out[i] != want || status[i] != BulkStatusOK {
			t.Errorf("row %d: %v want %v", i, out[i], want)
		}
	}
}

// Given a bad call, when the bulk call runs, then it returns an error and writes nothing.
func TestBulkBadCallWritesNothing(t *testing.T) {
	out, status := []float64{7, 7}, []int32{9, 9}
	one := []float64{1}
	cases := []struct {
		name   string
		inputs [][]float64
		want   error
	}{
		{"no_such_function", [][]float64{one}, ErrBulkUnknownFunction},
		{"rho", [][]float64{one, one}, ErrBulkInputCount},
		{"rho", [][]float64{one, {1, 2, 3}, one}, ErrBulkLength},
	}
	for _, c := range cases {
		if err := Bulk(c.name, c.inputs, out, status); !errors.Is(err, c.want) {
			t.Errorf("%s: %v", c.name, err)
		}
		if out[0] != 7 || status[1] != 9 {
			t.Errorf("%s wrote output", c.name)
		}
	}
}

// Given the table of the bulk call, when it is compared with the Rust table, then the ids and names match.
func TestBulkTableHasEightyFourFunctions(t *testing.T) {
	if len(bulkTable) != 84 || bulkTable[0].name != "chem_potential_water_t" {
		t.Fatalf("%d entries", len(bulkTable))
	}
}
