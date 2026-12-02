package teos10

import (
    "errors"
    "testing"
)

func rowInput(t *testing.T, e error, name string) {
    t.Helper()
    var input *InvalidInputError
    if !errors.As(e, &input) || input.Name != name {
        t.Fatalf("want InvalidInput:%s got %v", name, e)
    }
}

func potentialReplay[T Float](t *testing.T) {
    a := replay4(t, "pt_from_t", PtFromT[T])
    b := replay3(t, "pt0_from_t", Pt0FromT[T])
    if a.rows != 256 || a.errorRows != 8 || b.rows != 130 || b.errorRows != 6 {
        t.Fatal(a, b)
    }
}
func TestPtFromTReplay(t *testing.T) { potentialReplay[float64](t); potentialReplay[float32](t) }
