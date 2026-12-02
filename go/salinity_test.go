package teos10

import "testing"

func salinityReplay[T Float](t *testing.T) {
	reports := []replayReport{replay1(t, "sr_from_sp", SrFromSp[T]), replay1(t, "sp_from_sr", SpFromSr[T]), replay2(t, "sa_from_sp", SaFromSp[T]), replay2(t, "sp_from_sa", SpFromSa[T])}
	for i, r := range reports {
		want := [][2]int{{7, 2}, {7, 2}, {15, 3}, {12, 3}}[i]
		if r.rows != want[0] || r.errorRows != want[1] {
			t.Fatal(r, want)
		}
	}
}
func TestSalinityReplay(t *testing.T) { salinityReplay[float64](t); salinityReplay[float32](t) }
