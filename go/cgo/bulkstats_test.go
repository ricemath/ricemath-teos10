//go:build cgo && ricemath_capi

package teos10cgo

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	teos10 "ricemath.com/teos10"
)

// statsRows holds rows of the rho function: the third row is invalid (negative salinity).
func statsRows() (cols [][]float64, n int) {
	sa := []float64{35, 34, -1, 36, 35, 33.5, 35.5, 20}
	ct := []float64{10, 2, 10, 20, 10, 5, 15, 0}
	p := []float64{0, 1000, 0, 4000, 0, 500, 2000, 10}
	return [][]float64{sa, ct, p}, len(sa)
}

// reference summarises the good rows in two passes; it shares no code with the C library.
func reference(out []float64, status []int32) BulkSummary {
	var s BulkSummary
	var sum float64
	for i := range out {
		if status[i] != 0 || math.IsNaN(out[i]) {
			s.Failed++
			continue
		}
		if s.Count == 0 || out[i] < s.Min {
			s.Min, s.MinRow = out[i], uint64(i)
		}
		if s.Count == 0 || out[i] > s.Max {
			s.Max, s.MaxRow = out[i], uint64(i)
		}
		s.Count++
		sum += out[i]
	}
	if s.Count > 0 {
		s.Mean = sum / float64(s.Count)
		for i := range out {
			if status[i] == 0 && !math.IsNaN(out[i]) {
				s.M2 += (out[i] - s.Mean) * (out[i] - s.Mean)
			}
		}
	}
	return s
}

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-9*math.Max(1, math.Abs(b)) }

func sameSummary(t *testing.T, got, want BulkSummary) {
	t.Helper()
	if got.Count != want.Count || got.Failed != want.Failed || got.MinRow != want.MinRow ||
		got.MaxRow != want.MaxRow || got.Min != want.Min || got.Max != want.Max ||
		!near(got.Mean, want.Mean) || !near(got.M2, want.M2) {
		t.Fatalf("summary %+v, want %+v", got, want)
	}
}

func TestBulkWithStatsEqualsTwoPass(t *testing.T) {
	cols, n := statsRows()
	out, st := make([]float64, n), make([]int32, n)
	opts := &BulkOptions{
		Limits:    []float64{1025},
		Histogram: &HistogramSpec{Low: 1000, High: 1050, Bins: 5},
		Groups:    []uint32{0, 0, 1, 1, 0, 1, 0, 1}, GroupCount: 2,
	}
	got, err := BulkWithStats("rho", cols, out, st, opts)
	if err != nil {
		t.Fatal(err)
	}
	sameSummary(t, got.Summary, reference(out, st))
	if got.Summary.Failed != 1 || st[2] != teos10.BulkStatusInvalidInput {
		t.Fatalf("failed %d status %v", got.Summary.Failed, st)
	}
	var below, above uint64
	for i := range out {
		if st[i] == 0 {
			if out[i] < 1025 {
				below++
			} else {
				above++
			}
		}
	}
	if got.Limits[0].Below != below || got.Limits[0].AtOrAbove != above {
		t.Fatalf("limit %+v want %d %d", got.Limits[0], below, above)
	}
	var inHist uint64
	for _, c := range got.Histogram.Counts {
		inHist += c
	}
	if inHist+got.Histogram.Below+got.Histogram.Above != got.Summary.Count {
		t.Fatalf("histogram %+v", got.Histogram)
	}
	if len(got.Groups) != 2 || got.Groups[0].Count+got.Groups[1].Count != got.Summary.Count {
		t.Fatalf("groups %+v", got.Groups)
	}
	var wantFirst uint64
	for range n {
		wantFirst++
	}
	if got.FirstRow != wantFirst {
		t.Fatalf("first row %d", got.FirstRow)
	}
}

// checkSummaryMerge compares joined and empty summaries with the whole run.
func checkSummaryMerge(t *testing.T, a, b, want BulkSummary) {
	t.Helper()
	// Given two summaries, when merged, then they equal the joined input.
	joined := a
	if err := joined.Merge(b); err != nil {
		t.Fatal(err)
	}
	sameSummary(t, joined, want)
	var empty BulkSummary
	if err := empty.Merge(joined); err != nil {
		t.Fatal(err)
	}
	sameSummary(t, empty, joined)
	if err := joined.Merge(BulkSummary{}); err != nil {
		t.Fatal(err)
	}
	sameSummary(t, joined, want)
}

func TestBulkWithStatsMergeEqualsJoinedInput(t *testing.T) {
	cols, n := statsRows()
	wo, ws := make([]float64, n), make([]int32, n)
	opts := func(first uint64) *BulkOptions {
		return &BulkOptions{Limits: []float64{1025}, Histogram: &HistogramSpec{Low: 1000, High: 1050, Bins: 5}, FirstRow: first}
	}
	all, err := BulkWithStats("rho", cols, wo, ws, opts(0))
	if err != nil {
		t.Fatal(err)
	}
	cut := 3
	head := [][]float64{cols[0][:cut], cols[1][:cut], cols[2][:cut]}
	tail := [][]float64{cols[0][cut:], cols[1][cut:], cols[2][cut:]}
	a, err := BulkWithStats("rho", head, make([]float64, cut), make([]int32, cut), opts(0))
	if err != nil {
		t.Fatal(err)
	}
	b, err := BulkWithStats("rho", tail, make([]float64, n-cut), make([]int32, n-cut), opts(uint64(cut)))
	if err != nil {
		t.Fatal(err)
	}
	checkSummaryMerge(t, a.Summary, b.Summary, all.Summary)
	if err := a.Merge(b); err != nil {
		t.Fatal(err)
	}
	sameSummary(t, a.Summary, all.Summary)
	if a.Limits[0] != all.Limits[0] || a.Histogram.Below != all.Histogram.Below || a.Histogram.Above != all.Histogram.Above {
		t.Fatalf("merged %+v want %+v", a, all)
	}
	for i := range a.Histogram.Counts {
		if a.Histogram.Counts[i] != all.Histogram.Counts[i] {
			t.Fatalf("bin %d", i)
		}
	}
	// A different histogram does not merge, and nothing changes.
	other, err := BulkWithStats("rho", tail, make([]float64, n-cut), make([]int32, n-cut), &BulkOptions{})
	if err != nil {
		t.Fatal(err)
	}
	before := a.Summary
	if err := a.Merge(other); !errors.Is(err, ErrBulkStatsMismatch) || a.Summary != before {
		t.Fatalf("mismatch: %v", err)
	}
}

func TestBulkWithStatsNoOptionsEqualsPlainBulk(t *testing.T) {
	cols, n := statsRows()
	want, wantSt := make([]float64, n), make([]int32, n)
	if err := teos10.Bulk("rho", cols, want, wantSt); err != nil {
		t.Fatal(err)
	}
	for _, opts := range []*BulkOptions{nil, {}} {
		out, st := make([]float64, n), make([]int32, n)
		if _, err := BulkWithStats("rho", cols, out, st, opts); err != nil {
			t.Fatal(err)
		}
		for i := range out {
			sameBits := math.Float64bits(out[i]) == math.Float64bits(want[i]) || (math.IsNaN(out[i]) && math.IsNaN(want[i]))
			if st[i] != wantSt[i] || !sameBits {
				t.Fatalf("row %d: %v/%d want %v/%d", i, out[i], st[i], want[i], wantSt[i])
			}
		}
	}
}

func TestBulkWithStatsEmptyAndInvalid(t *testing.T) {
	got, err := BulkWithStats("rho", [][]float64{{}, {}, {}}, nil, nil, nil)
	if err != nil || got.Summary.Count != 0 || got.Summary.Failed != 0 || !math.IsNaN(got.Summary.Variance()) {
		t.Fatalf("empty: %+v %v", got, err)
	}
	cols := [][]float64{{-1, -2}, {10, 10}, {0, 0}}
	out, st := make([]float64, 2), make([]int32, 2)
	got, err = BulkWithStats("rho", cols, out, st, &BulkOptions{Limits: []float64{1}})
	if err != nil || got.Summary.Count != 0 || got.Summary.Failed != 2 || got.Limits[0].Below != 0 || got.Limits[0].AtOrAbove != 0 {
		t.Fatalf("all invalid: %+v %v", got, err)
	}
	if _, err := BulkWithStats("no_such", cols, out, st, nil); !errors.Is(err, teos10.ErrBulkUnknownFunction) {
		t.Fatal(err)
	}
	if _, err := BulkWithStats("rho", cols[:2], out, st, nil); !errors.Is(err, teos10.ErrBulkInputCount) {
		t.Fatal(err)
	}
	bad := &BulkOptions{Histogram: &HistogramSpec{Low: 2, High: 1, Bins: 3}}
	if _, err := BulkWithStats("rho", cols, out, st, bad); !errors.Is(err, ErrBulkStats) {
		t.Fatal(err)
	}
}

// Given generated oracle values, when their summaries merge, then a second pass agrees.
func TestSummaryMergeReplay(t *testing.T) {
	if OutputCount("rho") != 1 || OutputCount("no_such") != -1 {
		t.Fatal("output count")
	}
	data, err := os.ReadFile("../../tests/data/freezing_air.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var values []float64
	var merged BulkSummary
	for _, line := range strings.Split(string(data), "\n") {
		f := strings.Split(line, "\t")
		if len(f) != 8 || f[4] != "-" {
			continue
		}
		if OutputCount(f[0]) != 1 {
			t.Fatal("replay output count", f[0])
		}
		v, err := strconv.ParseFloat(f[5], 64)
		if err != nil {
			t.Fatal(err)
		}
		row := uint64(len(values))
		values = append(values, v)
		if err := merged.Merge(BulkSummary{Count: 1, Mean: v, MinRow: row, Min: v, MaxRow: row, Max: v}); err != nil {
			t.Fatal(err)
		}
	}
	if len(values) == 0 {
		t.Fatal("no replay rows")
	}
	sameSummary(t, merged, reference(values, make([]int32, len(values))))
}
