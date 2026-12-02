package mie

import "testing"

// checkBackAmplitude combines the S1 fixture replay with its backscatter identity.
func checkBackAmplitude[T Float](t *testing.T, a []T, s Complex[T]) {
	t.Helper()
	if is32[T]() || a[3] != -1 || a[0] < 0.1 || a[0] > 10 {
		return
	}
	q, want := must(QBack(a[0], m(a), work(a[0]))), 4*s.NormSqr()/(a[0]*a[0])
	checkObservable(t, abs(q-want) <= T(1e-10)*abs(want), a, q, want)
}
