package teos10

import "math"

// spec describes one uncertain function of N real inputs and one output.
type spec struct {
	names   []string
	limited []bool
	grad    func(v []float64, need []bool) ([]float64, error)
}

// lowerOf gives the lower range of each input: 0 for a limited input, else none.
func (s spec) lowerOf() []float64 {
	lo := make([]float64, len(s.limited))
	for i, l := range s.limited {
		if l {
			lo[i] = 0
		} else {
			lo[i] = math.NaN()
		}
	}
	return lo
}

func allTrue(n int) []bool {
	b := make([]bool, n)
	for i := range b {
		b[i] = true
	}
	return b
}

// propagateOne runs the shared propagation for a function with one output.
func propagateOne[T Float](s spec, plain T, plainErr error, v, u []T, r [][]T, need []bool) (Uncertain[T], error) {
	if len(v) != len(s.names) || len(u) != len(s.names) {
		return Uncertain[T]{}, &InvalidInputError{"value", "needs one value and one std_dev for each input"}
	}
	m := Model[T]{
		Names: s.names, Lower: s.lowerOf(), Plain: []T{plain}, PlainErr: plainErr,
		Gradient: func(x []float64, _ []int) ([][]float64, error) {
			g, err := s.grad(x, need)
			return [][]float64{g}, err
		},
	}
	out, err := Propagate(m, v, u, r)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return out[0], nil
}

// uOne gives the one-output U form: exact inputs give std_dev 0 with no gradient.
func uOne[T Float](s spec, plain T, plainErr error, in ...Measured[T]) (Uncertain[T], error) {
	if plainErr != nil {
		return Uncertain[T]{}, &PlainError{plainErr}
	}
	v, u := make([]T, len(in)), make([]T, len(in))
	need := make([]bool, len(in))
	exact := true
	for i, x := range in {
		v[i], u[i] = x.Value, x.StdDev
		need[i] = x.StdDev > 0
		exact = exact && x.StdDev == 0
	}
	if exact {
		return Uncertain[T]{Value: plain}, nil
	}
	o, err := propagateOne(s, plain, nil, v, u, nil, need)
	o.Gradient = nil
	return o, err
}

// propOne gives the one-output Propagate form.
func propOne[T Float](s spec, plain T, plainErr error, v, u []T, r [][]T) (Uncertain[T], error) {
	return propagateOne(s, plain, plainErr, v, u, r, allTrue(len(s.names)))
}

// plain3 calls a plain function of three inputs on slices, checking the length.
func plain3[T Float](f func(a, b, c T) (T, error), v []T) (T, error) {
	if len(v) != 3 {
		return 0, nil
	}
	return f(v[0], v[1], v[2])
}
