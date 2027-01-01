//go:build cgo && ricemath_capi

package teos10cgo

/*
#include <stdint.h>
#include <stdlib.h>
#include "ricemath_teos10_bulk.h"
*/
import "C"

import (
	"errors"
	"fmt"
	"math"
	"unsafe"

	teos10 "ricemath.com/teos10"
)

// ErrBulkStats identifies statistics options that the C library refuses (a bad histogram or bad
// group numbers).
var ErrBulkStats = errors.New("bad bulk statistics options")

// ErrBulkStatsMismatch identifies two statistics that do not describe the same limits, histogram
// and groups, so they cannot merge.
var ErrBulkStatsMismatch = errors.New("bulk statistics do not match")

// HistogramSpec asks for Bins equal bins from Low (included) to High (excluded).
type HistogramSpec struct {
	Low, High float64
	Bins      int
}

// BulkOptions is the options value of BulkWithStats. The zero value (or nil) asks for the summary
// only. The statistics describe the results of the formula, not the uncertainty of the inputs.
type BulkOptions struct {
	// Limits: the rows below each limit and at or above it are counted.
	Limits []float64
	// Histogram is nil for no histogram.
	Histogram *HistogramSpec
	// Groups holds the group number (0, 1, 2, ...) of each row of the whole file; nil for no groups.
	Groups []uint32
	// GroupCount is the number of groups; it is needed when Groups is not nil.
	GroupCount int
	// FirstRow is the row number of row 0 of this call in the whole file.
	FirstRow uint64
}

// BulkSummary is the summary of the valid rows. A failed row is counted in Failed and left out of
// every other field. Min and Max (and their rows) are valid when Count is more than 0.
type BulkSummary struct {
	Count, Failed uint64
	Mean, M2      float64
	MinRow        uint64
	Min           float64
	MaxRow        uint64
	Max           float64
}

// Variance is the sample variance, or NaN for fewer than two values.
func (s BulkSummary) Variance() float64 {
	if s.Count < 2 {
		return math.NaN()
	}
	return s.M2 / float64(s.Count-1)
}

// Merge adds the other summary to s. The C library merges; other retains its value.
func (s *BulkSummary) Merge(other BulkSummary) error {
	a, b := toCSummary(*s), toCSummary(other)
	if err := codeError(C.rm_teos10_bulk_summary_merge(&a, &b)); err != nil {
		return err
	}
	*s = fromCSummary(a)
	return nil
}

// OutputCount returns the number of result columns, or -1 for an unknown bulk name.
func OutputCount(name string) int {
	cname := C.CString(name)
	defer C.free(unsafe.Pointer(cname))
	id := C.rm_teos10_bulk_function_id(cname)
	if id < 0 {
		return -1
	}
	return int(C.rm_teos10_bulk_output_count(C.uint32_t(id)))
}

// BulkLimitCount holds the valid rows below a limit and at the limit or above it.
type BulkLimitCount struct {
	Limit            float64
	Below, AtOrAbove uint64
}

// BulkHistogram holds the counts of the bins and the rows outside the edges.
type BulkHistogram struct {
	Low, High    float64
	Counts       []uint64
	Below, Above uint64
}

// BulkStatistics holds the statistics of one or more bulk calls. The C library counts and merges;
// no statistic is calculated in Go.
type BulkStatistics struct {
	// FirstRow is the row number after the last row of the calls.
	FirstRow  uint64
	Summary   BulkSummary
	Limits    []BulkLimitCount
	Histogram *BulkHistogram
	// Groups holds one summary for each group.
	Groups []BulkSummary
}

func cMem(n int) unsafe.Pointer { return C.calloc(C.size_t(max(n, 1)), 1) }

// cStats is a statistics structure with its arrays, all in C memory.
type cStats struct {
	s      *C.rm_teos10_bulk_stats
	groups []uint32
}

func (c *cStats) free() {
	s := c.s
	C.free(unsafe.Pointer(s.limits))
	C.free(unsafe.Pointer(s.hist_counts))
	C.free(unsafe.Pointer(s.group_ids))
	C.free(unsafe.Pointer(s.groups))
	C.free(unsafe.Pointer(s))
}

func toC(st *BulkStatistics, groupIDs []uint32) *cStats {
	s := (*C.rm_teos10_bulk_stats)(cMem(int(unsafe.Sizeof(C.rm_teos10_bulk_stats{}))))
	s.size = C.rm_teos10_bulk_stats_size()
	s.first_row = C.uint64_t(st.FirstRow)
	s.summary = toCSummary(st.Summary)
	if n := len(st.Limits); n > 0 {
		s.limits = (*C.rm_teos10_limit)(cMem(n * int(unsafe.Sizeof(C.rm_teos10_limit{}))))
		s.n_limits = C.size_t(n)
		ls := unsafe.Slice(s.limits, n)
		for i := range ls {
			p := &ls[i]
			p.limit = C.double(st.Limits[i].Limit)
			p.below = C.uint64_t(st.Limits[i].Below)
			p.at_or_above = C.uint64_t(st.Limits[i].AtOrAbove)
		}
	}
	if h := st.Histogram; h != nil {
		s.hist_low, s.hist_high = C.double(h.Low), C.double(h.High)
		s.hist_bins = C.size_t(len(h.Counts))
		s.hist_counts = (*C.uint64_t)(cMem(len(h.Counts) * 8))
		for i, v := range h.Counts {
			unsafe.Slice(s.hist_counts, len(h.Counts))[i] = C.uint64_t(v)
		}
		s.hist_below, s.hist_above = C.uint64_t(h.Below), C.uint64_t(h.Above)
	}
	if st.Groups != nil {
		n := len(st.Groups)
		s.groups = (*C.rm_teos10_summary)(cMem(n * int(unsafe.Sizeof(C.rm_teos10_summary{}))))
		s.n_groups = C.size_t(n)
		for i, g := range st.Groups {
			unsafe.Slice(s.groups, n)[i] = toCSummary(g)
		}
	}
	if len(groupIDs) > 0 {
		s.group_ids = (*C.uint32_t)(cMem(len(groupIDs) * 4))
		copy(unsafe.Slice((*uint32)(unsafe.Pointer(s.group_ids)), len(groupIDs)), groupIDs)
		s.n_group_ids = C.size_t(len(groupIDs))
	}
	return &cStats{s: s}
}

func toCSummary(g BulkSummary) C.rm_teos10_summary {
	return C.rm_teos10_summary{
		count: C.uint64_t(g.Count), failed: C.uint64_t(g.Failed), mean: C.double(g.Mean), m2: C.double(g.M2),
		min_row: C.uint64_t(g.MinRow), min_value: C.double(g.Min),
		max_row: C.uint64_t(g.MaxRow), max_value: C.double(g.Max),
	}
}

func fromCSummary(c C.rm_teos10_summary) BulkSummary {
	return BulkSummary{
		Count: uint64(c.count), Failed: uint64(c.failed), Mean: float64(c.mean), M2: float64(c.m2),
		MinRow: uint64(c.min_row), Min: float64(c.min_value), MaxRow: uint64(c.max_row), Max: float64(c.max_value),
	}
}

func fromC(c *cStats) *BulkStatistics {
	s := c.s
	out := &BulkStatistics{FirstRow: uint64(s.first_row), Summary: fromCSummary(s.summary)}
	if n := int(s.n_limits); n > 0 {
		for _, l := range unsafe.Slice(s.limits, n) {
			out.Limits = append(out.Limits, BulkLimitCount{float64(l.limit), uint64(l.below), uint64(l.at_or_above)})
		}
	}
	if s.hist_counts != nil {
		h := &BulkHistogram{
			Low: float64(s.hist_low), High: float64(s.hist_high),
			Below: uint64(s.hist_below), Above: uint64(s.hist_above),
		}
		for _, v := range unsafe.Slice(s.hist_counts, int(s.hist_bins)) {
			h.Counts = append(h.Counts, uint64(v))
		}
		out.Histogram = h
	}
	if n := int(s.n_groups); n > 0 {
		out.Groups = make([]BulkSummary, 0, n)
		for _, g := range unsafe.Slice(s.groups, n) {
			out.Groups = append(out.Groups, fromCSummary(g))
		}
	}
	return out
}

func codeError(code C.int32_t) error {
	switch code {
	case 0:
		return nil
	case C.RM_TEOS10_BULK_UNKNOWN_FUNCTION:
		return teos10.ErrBulkUnknownFunction
	case C.RM_TEOS10_BULK_INPUT_COUNT:
		return teos10.ErrBulkInputCount
	case C.RM_TEOS10_BULK_STATS_BAD:
		return ErrBulkStats
	case C.RM_TEOS10_BULK_STATS_MISMATCH:
		return ErrBulkStatsMismatch
	}
	return fmt.Errorf("ricemath teos10: bulk call failed with code %d", int(code))
}

// BulkWithStats is the second form of teos10.Bulk: it runs the function name for each row of the
// columns (the same rules as teos10.Bulk) and also returns the statistics that opts asks for. A nil
// opts asks for the summary only. The C library calculates the statistics. A bad call returns an
// error and writes nothing.
func BulkWithStats(name string, inputs [][]float64, out []float64, status []int32, opts *BulkOptions) (*BulkStatistics, error) {
	if opts == nil {
		opts = &BulkOptions{}
	}
	rows := len(out)
	if len(status) != rows {
		return nil, teos10.ErrBulkLength
	}
	cname := C.CString(name)
	defer C.free(unsafe.Pointer(cname))
	id := C.rm_teos10_bulk_function_id(cname)
	if id < 0 {
		return nil, teos10.ErrBulkUnknownFunction
	}
	if int(C.rm_teos10_bulk_input_count(C.uint32_t(id))) != len(inputs) {
		return nil, teos10.ErrBulkInputCount
	}
	for _, col := range inputs {
		if len(col) != rows && len(col) != 1 {
			return nil, teos10.ErrBulkLength
		}
	}
	cols, freeCols := marshalColumns(inputs, rows)
	defer freeCols()
	res, st := cMem(rows*8), cMem(rows*4)
	defer C.free(res)
	defer C.free(st)
	outs := cMem(8)
	defer C.free(outs)
	*(*unsafe.Pointer)(outs) = res

	init, err := initialStats(opts)
	if err != nil {
		return nil, err
	}
	c := toC(init, opts.Groups)
	defer c.free()
	code := C.rm_teos10_bulk_call_stats(C.uint32_t(id), C.size_t(rows),
		(**C.double)(unsafe.Pointer(cols)), C.size_t(len(inputs)),
		(**C.double)(outs), 1, (*C.int32_t)(st), c.s)
	if err = codeError(code); err != nil {
		return nil, err
	}
	copy(out, unsafe.Slice((*float64)(res), max(rows, 1))[:rows])
	copy(status, unsafe.Slice((*int32)(st), max(rows, 1))[:rows])
	return fromC(c), nil
}

// marshalColumns copies the input columns to C memory (a one-element column is repeated for each
// row). The returned function frees all of it.
func marshalColumns(inputs [][]float64, rows int) (unsafe.Pointer, func()) {
	cols := cMem(len(inputs) * 8)
	mems := make([]unsafe.Pointer, 0, len(inputs))
	ptrs := unsafe.Slice((*unsafe.Pointer)(cols), max(len(inputs), 1))
	for k, col := range inputs {
		m := cMem(rows * 8)
		mems = append(mems, m)
		ptrs[k] = m
		dst := unsafe.Slice((*float64)(m), max(rows, 1))
		for i := 0; i < rows; i++ {
			if len(col) == 1 {
				dst[i] = col[0]
			} else {
				dst[i] = col[i]
			}
		}
	}
	return cols, func() {
		for _, m := range mems {
			C.free(m)
		}
		C.free(cols)
	}
}

// initialStats builds the zero statistics that the options ask for.
func initialStats(opts *BulkOptions) (*BulkStatistics, error) {
	init := &BulkStatistics{FirstRow: opts.FirstRow, Limits: make([]BulkLimitCount, len(opts.Limits))}
	for i, l := range opts.Limits {
		init.Limits[i].Limit = l
	}
	if h := opts.Histogram; h != nil {
		if h.Bins < 1 {
			return nil, ErrBulkStats
		}
		init.Histogram = &BulkHistogram{Low: h.Low, High: h.High, Counts: make([]uint64, h.Bins)}
	}
	if opts.Groups != nil {
		init.Groups = make([]BulkSummary, opts.GroupCount)
	}
	return init, nil
}

// Merge adds other to s (the merge of two parts of a split run). The C library merges. Both must
// have the same limits, histogram and number of groups, else ErrBulkStatsMismatch; then s does not
// change. FirstRow of s does not change.
func (s *BulkStatistics) Merge(other *BulkStatistics) error {
	a, b := toC(s, nil), toC(other, nil)
	defer a.free()
	defer b.free()
	if err := codeError(C.rm_teos10_bulk_stats_merge(a.s, b.s)); err != nil {
		return err
	}
	merged := fromC(a)
	merged.FirstRow = s.FirstRow
	*s = *merged
	return nil
}
