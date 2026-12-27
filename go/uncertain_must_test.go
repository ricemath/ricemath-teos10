package teos10

// mustAny returns v and panics when the call that produced it failed: a test input that is
// valid by construction must not fail, and a panic shows the failing call at once.
func mustAny[T any](v T, e error) T {
	if e != nil {
		panic(e)
	}
	return v
}
