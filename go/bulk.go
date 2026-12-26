package teos10

import (
	"errors"
	"math"
)

// Status codes of a row of a bulk call. They are the codes of the Rust, C and Python bulk call.
const (
	BulkStatusOK            int32 = 0
	BulkStatusInvalidInput  int32 = 1
	BulkStatusNoValue       int32 = 2
	BulkStatusNoConvergence int32 = 3
)

var (
	// ErrBulkUnknownFunction identifies a name that is not in the bulk table.
	ErrBulkUnknownFunction = errors.New("unknown bulk function")
	// ErrBulkInputCount identifies a wrong number of input columns.
	ErrBulkInputCount = errors.New("wrong number of input columns")
	// ErrBulkLength identifies a column whose length is neither the number of rows nor 1.
	ErrBulkLength = errors.New("column length differs from the number of rows")
)

type bulkEntry struct {
	name string
	n    int
	f    func([]float64) (float64, error)
}

// Bulk calls the plain function name for each row of the columns in inputs. The number of rows is
// len(out); status has the same length. An input column of length 1 is used for every row. A bad
// row has NaN in out and its code in status (0 for a good row). A bad call returns an error and
// writes nothing. It allocates nothing.
func Bulk(name string, inputs [][]float64, out []float64, status []int32) error {
	var entry *bulkEntry
	for i := range bulkTable {
		if bulkTable[i].name == name {
			entry = &bulkTable[i]
			break
		}
	}
	if entry == nil {
		return ErrBulkUnknownFunction
	}
	if len(inputs) != entry.n {
		return ErrBulkInputCount
	}
	rows := len(out)
	if len(status) != rows {
		return ErrBulkLength
	}
	for _, col := range inputs {
		if len(col) != rows && len(col) != 1 {
			return ErrBulkLength
		}
	}
	var args [8]float64
	for i := 0; i < rows; i++ {
		for k, col := range inputs {
			if len(col) == 1 {
				args[k] = col[0]
			} else {
				args[k] = col[i]
			}
		}
		v, err := entry.f(args[:entry.n])
		switch {
		case err == nil:
			out[i], status[i] = v, BulkStatusOK
		case errors.Is(err, ErrNoValue):
			out[i], status[i] = math.NaN(), BulkStatusNoValue
		case errors.Is(err, ErrNoConvergence):
			out[i], status[i] = math.NaN(), BulkStatusNoConvergence
		default:
			out[i], status[i] = math.NaN(), BulkStatusInvalidInput
		}
	}
	return nil
}
