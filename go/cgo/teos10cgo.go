//go:build cgo

package teos10cgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_teos10_capi.a -ldl -lpthread -lm
#include <stdint.h>
#include <stdlib.h>
#include "ricemath_teos10.h"

typedef void (*anyfn)(void);
typedef rm_teos10_error_detail detail_t;

// One trampoline per float type: the counts of integer and float arguments pick the C signature.
#define TRAMPOLINE(NAME, T)                                                                      \
	static int32_t NAME(anyfn f, int nu, const uint32_t *u, int n, const T *a, T *o, detail_t *d) { \
		switch (nu * 8 + n) {                                                                      \
		case 1: return ((int32_t (*)(T, T *, detail_t *))f)(a[0], o, d);                           \
		case 2: return ((int32_t (*)(T, T, T *, detail_t *))f)(a[0], a[1], o, d);                  \
		case 3: return ((int32_t (*)(T, T, T, T *, detail_t *))f)(a[0], a[1], a[2], o, d);         \
		case 4: return ((int32_t (*)(T, T, T, T, T *, detail_t *))f)(a[0], a[1], a[2], a[3], o, d); \
		case 5: return ((int32_t (*)(T, T, T, T, T, T *, detail_t *))f)(a[0], a[1], a[2], a[3], a[4], o, d); \
		case 6: return ((int32_t (*)(T, T, T, T, T, T, T *, detail_t *))f)(a[0], a[1], a[2], a[3], a[4], a[5], o, d); \
		case 7: return ((int32_t (*)(T, T, T, T, T, T, T, T *, detail_t *))f)(a[0], a[1], a[2], a[3], a[4], a[5], a[6], o, d); \
		case 18: return ((int32_t (*)(uint32_t, uint32_t, T, T, T *, detail_t *))f)(u[0], u[1], a[0], a[1], o, d); \
		case 27: return ((int32_t (*)(uint32_t, uint32_t, uint32_t, T, T, T, T *, detail_t *))f)(u[0], u[1], u[2], a[0], a[1], a[2], o, d); \
		}                                                                                          \
		return RM_TEOS10_UNKNOWN_ERROR;                                                            \
	}
TRAMPOLINE(call_f64, double)
TRAMPOLINE(call_f32, float)
*/
import "C"

import (
	"fmt"
	"unsafe"

	teos10 "github.com/ricemath/ricemath-teos10-rust/go"
)

// The argument positions of the C code are zero-based; the record field gives the Rust input name.

func goString(p *C.char) string { return C.GoString(p) }

// statusError maps a C status and its error record to an error of package teos10.
func statusError(status C.int32_t, d *C.detail_t) error {
	kind, position := int(status)&0xff, int(status)>>8-1
	field, reason := goString(&d.field[0]), goString(&d.reason[0])
	switch kind {
	case C.RM_TEOS10_INVALID_INPUT:
		if field == "" {
			field = fmt.Sprintf("argument %d", position)
		}
		return &teos10.InvalidInputError{Name: field, Reason: reason}
	case C.RM_TEOS10_NO_VALUE:
		return &teos10.NoValueError{Reason: reason}
	case C.RM_TEOS10_NO_CONVERGENCE:
		return &teos10.NoConvergenceError{Reason: reason}
	case C.RM_TEOS10_NULL_POINTER:
		return fmt.Errorf("ricemath teos10: RM_TEOS10_NULL_POINTER (status %d)", int(status))
	case C.RM_TEOS10_PANIC:
		return fmt.Errorf("ricemath teos10: RM_TEOS10_PANIC (status %d)", int(status))
	}
	return fmt.Errorf("ricemath teos10: RM_TEOS10_UNKNOWN_ERROR (status %d)", int(status))
}

// call runs one C function with its own error record.
func call[T float32 | float64](f C.anyfn, u []uint32, a ...T) (T, error) {
	var out T
	if err := callInto(f, u, &out, a); err != nil {
		return 0, err
	}
	return out, nil
}

// callInto runs one C function that writes its results from out onward (one or more values).
func callInto[T float32 | float64](f C.anyfn, u []uint32, out *T, a []T) error {
	var d C.detail_t
	var status C.int32_t
	var up *C.uint32_t
	if len(u) > 0 {
		up = (*C.uint32_t)(unsafe.Pointer(&u[0]))
	}
	switch o := any(out).(type) {
	case *float64:
		status = C.call_f64(f, C.int(len(u)), up, C.int(len(a)), (*C.double)(unsafe.Pointer(&any(a).([]float64)[0])), (*C.double)(o), &d)
	case *float32:
		status = C.call_f32(f, C.int(len(u)), up, C.int(len(a)), (*C.float)(unsafe.Pointer(&any(a).([]float32)[0])), (*C.float)(o), &d)
	}
	if status != C.RM_TEOS10_OK {
		return statusError(status, &d)
	}
	return nil
}

// call2 runs a C function that writes two results.
func call2[T float32 | float64](f C.anyfn, a ...T) ([2]T, error) {
	var out [2]T
	err := callInto(f, nil, &out[0], a)
	return out, err
}

// call3 runs a C function that writes three results.
func call3[T float32 | float64](f C.anyfn, a ...T) ([3]T, error) {
	var out [3]T
	err := callInto(f, nil, &out[0], a)
	return out, err
}

// turnerProfile checks the lengths like package teos10, then calls the C function through run.
func turnerProfile[T float32 | float64](sa, ct, p, tu, rsubrho, pMid []T, run func(n int, d *C.detail_t) C.int32_t) error {
	if len(sa) < 2 {
		return &teos10.InvalidInputError{Name: "sa", Reason: "must contain at least two bottles"}
	}
	for i, in := range [][]T{ct, p} {
		if len(in) != len(sa) {
			return &teos10.InvalidInputError{Name: []string{"ct", "p"}[i], Reason: "length must equal sa length"}
		}
	}
	for i, out := range [][]T{tu, rsubrho, pMid} {
		if len(out) != len(sa)-1 {
			return &teos10.InvalidInputError{Name: []string{"tu", "rsubrho", "p_mid"}[i], Reason: "length must equal sa length minus one"}
		}
	}
	var d C.detail_t
	if status := run(len(sa), &d); status != C.RM_TEOS10_OK {
		return statusError(status, &d)
	}
	return nil
}

// TurnerProfile is teos10.TurnerProfile over rm_teos10_turner_profile.
func TurnerProfile(sa, ct, p, tu, rsubrho, pMid []float64) error {
	return turnerProfile(sa, ct, p, tu, rsubrho, pMid, func(n int, d *C.detail_t) C.int32_t {
		return C.rm_teos10_turner_profile((*C.double)(&sa[0]), (*C.double)(&ct[0]), (*C.double)(&p[0]), C.size_t(n), (*C.double)(&tu[0]), (*C.double)(&rsubrho[0]), (*C.double)(&pMid[0]), d)
	})
}

// TurnerProfileF32 is teos10.TurnerProfile over rm_teos10_turner_profile_f32.
func TurnerProfileF32(sa, ct, p, tu, rsubrho, pMid []float32) error {
	return turnerProfile(sa, ct, p, tu, rsubrho, pMid, func(n int, d *C.detail_t) C.int32_t {
		return C.rm_teos10_turner_profile_f32((*C.float)(&sa[0]), (*C.float)(&ct[0]), (*C.float)(&p[0]), C.size_t(n), (*C.float)(&tu[0]), (*C.float)(&rsubrho[0]), (*C.float)(&pMid[0]), d)
	})
}

// MeltingIceIntoSeawater is teos10.MeltingIceIntoSeawater over rm_teos10_melting_ice_into_seawater.
func MeltingIceIntoSeawater(sa, ct, p, wIh, tIh float64) (float64, float64, error) {
	out, err := call2(C.anyfn(C.rm_teos10_melting_ice_into_seawater), sa, ct, p, wIh, tIh)
	return out[0], out[1], err
}

// MeltingIceIntoSeawaterF32 is teos10.MeltingIceIntoSeawater over rm_teos10_melting_ice_into_seawater_f32.
func MeltingIceIntoSeawaterF32(sa, ct, p, wIh, tIh float32) (float32, float32, error) {
	out, err := call2(C.anyfn(C.rm_teos10_melting_ice_into_seawater_f32), sa, ct, p, wIh, tIh)
	return out[0], out[1], err
}

// CtFirstDerivatives is teos10.CtFirstDerivatives over rm_teos10_ct_first_derivatives.
func CtFirstDerivatives(sa, pt float64) ([2]float64, error) {
	return call2(C.anyfn(C.rm_teos10_ct_first_derivatives), sa, pt)
}

// CtFirstDerivativesF32 is teos10.CtFirstDerivatives over rm_teos10_ct_first_derivatives_f32.
func CtFirstDerivativesF32(sa, pt float32) ([2]float32, error) {
	return call2(C.anyfn(C.rm_teos10_ct_first_derivatives_f32), sa, pt)
}

// CtFirstDerivativesWrtT is teos10.CtFirstDerivativesWrtT over rm_teos10_ct_first_derivatives_wrt_t.
func CtFirstDerivativesWrtT(sa, t, p float64) ([3]float64, error) {
	return call3(C.anyfn(C.rm_teos10_ct_first_derivatives_wrt_t), sa, t, p)
}

// CtFirstDerivativesWrtTF32 is teos10.CtFirstDerivativesWrtT over rm_teos10_ct_first_derivatives_wrt_t_f32.
func CtFirstDerivativesWrtTF32(sa, t, p float32) ([3]float32, error) {
	return call3(C.anyfn(C.rm_teos10_ct_first_derivatives_wrt_t_f32), sa, t, p)
}

// PtFirstDerivatives is teos10.PtFirstDerivatives over rm_teos10_pt_first_derivatives.
func PtFirstDerivatives(sa, ct float64) ([2]float64, error) {
	return call2(C.anyfn(C.rm_teos10_pt_first_derivatives), sa, ct)
}

// PtFirstDerivativesF32 is teos10.PtFirstDerivatives over rm_teos10_pt_first_derivatives_f32.
func PtFirstDerivativesF32(sa, ct float32) ([2]float32, error) {
	return call2(C.anyfn(C.rm_teos10_pt_first_derivatives_f32), sa, ct)
}

// CtFreezingFirstDerivatives is teos10.CtFreezingFirstDerivatives over rm_teos10_ct_freezing_first_derivatives.
func CtFreezingFirstDerivatives(sa, p float64) ([2]float64, error) {
	return call2(C.anyfn(C.rm_teos10_ct_freezing_first_derivatives), sa, p)
}

// CtFreezingFirstDerivativesF32 is teos10.CtFreezingFirstDerivatives over rm_teos10_ct_freezing_first_derivatives_f32.
func CtFreezingFirstDerivativesF32(sa, p float32) ([2]float32, error) {
	return call2(C.anyfn(C.rm_teos10_ct_freezing_first_derivatives_f32), sa, p)
}

// profile checks the lengths like package teos10, then calls the C profile function.
func profile[T float32 | float64](sa, ct, p []T, grav T, n2, pMid []T, f func(n int, g T, d *C.detail_t) C.int32_t) error {
	if len(sa) < 2 {
		return &teos10.InvalidInputError{Name: "sa", Reason: "must contain at least two bottles"}
	}
	for i, in := range [][]T{ct, p} {
		if len(in) != len(sa) {
			return &teos10.InvalidInputError{Name: []string{"ct", "p"}[i], Reason: "length must equal sa length"}
		}
	}
	for i, out := range [][]T{n2, pMid} {
		if len(out) != len(sa)-1 {
			return &teos10.InvalidInputError{Name: []string{"n2", "p_mid"}[i], Reason: "length must equal sa length minus one"}
		}
	}
	var d C.detail_t
	if status := f(len(sa), grav, &d); status != C.RM_TEOS10_OK {
		return statusError(status, &d)
	}
	return nil
}

// NSquaredProfile is teos10.NSquaredProfile over rm_teos10_n_squared_profile.
func NSquaredProfile(sa, ct, p []float64, grav float64, n2, pMid []float64) error {
	return profile(sa, ct, p, grav, n2, pMid, func(n int, g float64, d *C.detail_t) C.int32_t {
		return C.rm_teos10_n_squared_profile((*C.double)(&sa[0]), (*C.double)(&ct[0]), (*C.double)(&p[0]), C.size_t(n), C.double(g), (*C.double)(&n2[0]), (*C.double)(&pMid[0]), d)
	})
}

// NSquaredProfileF32 is teos10.NSquaredProfile over rm_teos10_n_squared_profile_f32.
func NSquaredProfileF32(sa, ct, p []float32, grav float32, n2, pMid []float32) error {
	return profile(sa, ct, p, grav, n2, pMid, func(n int, g float32, d *C.detail_t) C.int32_t {
		return C.rm_teos10_n_squared_profile_f32((*C.float)(&sa[0]), (*C.float)(&ct[0]), (*C.float)(&p[0]), C.size_t(n), C.float(g), (*C.float)(&n2[0]), (*C.float)(&pMid[0]), d)
	})
}

// SrFromSp is teos10.SrFromSp over rm_teos10_sr_from_sp.
func SrFromSp(x0 float64) (float64, error) { return call(C.anyfn(C.rm_teos10_sr_from_sp), nil, x0) }

// SrFromSpF32 is teos10.SrFromSp over rm_teos10_sr_from_sp_f32.
func SrFromSpF32(x0 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_sr_from_sp_f32), nil, x0)
}

// SpFromSr is teos10.SpFromSr over rm_teos10_sp_from_sr.
func SpFromSr(x0 float64) (float64, error) { return call(C.anyfn(C.rm_teos10_sp_from_sr), nil, x0) }

// SpFromSrF32 is teos10.SpFromSr over rm_teos10_sp_from_sr_f32.
func SpFromSrF32(x0 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_sp_from_sr_f32), nil, x0)
}

// SaFromSp is teos10.SaFromSp over rm_teos10_sa_from_sp.
func SaFromSp(x0, x1 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_sa_from_sp), nil, x0, x1)
}

// SaFromSpF32 is teos10.SaFromSp over rm_teos10_sa_from_sp_f32.
func SaFromSpF32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_sa_from_sp_f32), nil, x0, x1)
}

// SpFromSa is teos10.SpFromSa over rm_teos10_sp_from_sa.
func SpFromSa(x0, x1 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_sp_from_sa), nil, x0, x1)
}

// SpFromSaF32 is teos10.SpFromSa over rm_teos10_sp_from_sa_f32.
func SpFromSaF32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_sp_from_sa_f32), nil, x0, x1)
}

// PtFromT is teos10.PtFromT over rm_teos10_pt_from_t.
func PtFromT(x0, x1, x2, x3 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_pt_from_t), nil, x0, x1, x2, x3)
}

// PtFromTF32 is teos10.PtFromT over rm_teos10_pt_from_t_f32.
func PtFromTF32(x0, x1, x2, x3 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_pt_from_t_f32), nil, x0, x1, x2, x3)
}

// Pt0FromT is teos10.Pt0FromT over rm_teos10_pt0_from_t.
func Pt0FromT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_pt0_from_t), nil, x0, x1, x2)
}

// Pt0FromTF32 is teos10.Pt0FromT over rm_teos10_pt0_from_t_f32.
func Pt0FromTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_pt0_from_t_f32), nil, x0, x1, x2)
}

// RhoT is teos10.RhoT over rm_teos10_rho_t.
func RhoT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_rho_t), nil, x0, x1, x2)
}

// RhoTF32 is teos10.RhoT over rm_teos10_rho_t_f32.
func RhoTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_rho_t_f32), nil, x0, x1, x2)
}

// SpecvolT is teos10.SpecvolT over rm_teos10_specvol_t.
func SpecvolT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_specvol_t), nil, x0, x1, x2)
}

// SpecvolTF32 is teos10.SpecvolT over rm_teos10_specvol_t_f32.
func SpecvolTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_specvol_t_f32), nil, x0, x1, x2)
}

// AlphaWrtT is teos10.AlphaWrtT over rm_teos10_alpha_wrt_t.
func AlphaWrtT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_alpha_wrt_t), nil, x0, x1, x2)
}

// AlphaWrtTF32 is teos10.AlphaWrtT over rm_teos10_alpha_wrt_t_f32.
func AlphaWrtTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_alpha_wrt_t_f32), nil, x0, x1, x2)
}

// BetaConstT is teos10.BetaConstT over rm_teos10_beta_const_t.
func BetaConstT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_beta_const_t), nil, x0, x1, x2)
}

// BetaConstTF32 is teos10.BetaConstT over rm_teos10_beta_const_t_f32.
func BetaConstTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_beta_const_t_f32), nil, x0, x1, x2)
}

// KappaT is teos10.KappaT over rm_teos10_kappa_t.
func KappaT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_kappa_t), nil, x0, x1, x2)
}

// KappaTF32 is teos10.KappaT over rm_teos10_kappa_t_f32.
func KappaTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_kappa_t_f32), nil, x0, x1, x2)
}

// KappaConstT is teos10.KappaConstT over rm_teos10_kappa_const_t.
func KappaConstT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_kappa_const_t), nil, x0, x1, x2)
}

// KappaConstTF32 is teos10.KappaConstT over rm_teos10_kappa_const_t_f32.
func KappaConstTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_kappa_const_t_f32), nil, x0, x1, x2)
}

// SoundSpeedT is teos10.SoundSpeedT over rm_teos10_sound_speed_t.
func SoundSpeedT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_sound_speed_t), nil, x0, x1, x2)
}

// SoundSpeedTF32 is teos10.SoundSpeedT over rm_teos10_sound_speed_t_f32.
func SoundSpeedTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_sound_speed_t_f32), nil, x0, x1, x2)
}

// Gibbs is teos10.Gibbs over rm_teos10_gibbs.
func Gibbs(ns, nt, np uint32, x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_gibbs), []uint32{ns, nt, np}, x0, x1, x2)
}

// GibbsF32 is teos10.Gibbs over rm_teos10_gibbs_f32.
func GibbsF32(ns, nt, np uint32, x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_gibbs_f32), []uint32{ns, nt, np}, x0, x1, x2)
}

// PotEnthalpyFromPt is teos10.PotEnthalpyFromPt over rm_teos10_pot_enthalpy_from_pt.
func PotEnthalpyFromPt(x0, x1 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_pot_enthalpy_from_pt), nil, x0, x1)
}

// PotEnthalpyFromPtF32 is teos10.PotEnthalpyFromPt over rm_teos10_pot_enthalpy_from_pt_f32.
func PotEnthalpyFromPtF32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_pot_enthalpy_from_pt_f32), nil, x0, x1)
}

// CtFromPt is teos10.CtFromPt over rm_teos10_ct_from_pt.
func CtFromPt(x0, x1 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_ct_from_pt), nil, x0, x1)
}

// CtFromPtF32 is teos10.CtFromPt over rm_teos10_ct_from_pt_f32.
func CtFromPtF32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_ct_from_pt_f32), nil, x0, x1)
}

// PtFromCt is teos10.PtFromCt over rm_teos10_pt_from_ct.
func PtFromCt(x0, x1 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_pt_from_ct), nil, x0, x1)
}

// PtFromCtF32 is teos10.PtFromCt over rm_teos10_pt_from_ct_f32.
func PtFromCtF32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_pt_from_ct_f32), nil, x0, x1)
}

// CtFromT is teos10.CtFromT over rm_teos10_ct_from_t.
func CtFromT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_ct_from_t), nil, x0, x1, x2)
}

// CtFromTF32 is teos10.CtFromT over rm_teos10_ct_from_t_f32.
func CtFromTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_ct_from_t_f32), nil, x0, x1, x2)
}

// TFromCt is teos10.TFromCt over rm_teos10_t_from_ct.
func TFromCt(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_t_from_ct), nil, x0, x1, x2)
}

// TFromCtF32 is teos10.TFromCt over rm_teos10_t_from_ct_f32.
func TFromCtF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_t_from_ct_f32), nil, x0, x1, x2)
}

// Rho is teos10.Rho over rm_teos10_rho.
func Rho(x0, x1, x2 float64) (float64, error) { return call(C.anyfn(C.rm_teos10_rho), nil, x0, x1, x2) }

// RhoF32 is teos10.Rho over rm_teos10_rho_f32.
func RhoF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_rho_f32), nil, x0, x1, x2)
}

// Specvol is teos10.Specvol over rm_teos10_specvol.
func Specvol(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_specvol), nil, x0, x1, x2)
}

// SpecvolF32 is teos10.Specvol over rm_teos10_specvol_f32.
func SpecvolF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_specvol_f32), nil, x0, x1, x2)
}

// Alpha is teos10.Alpha over rm_teos10_alpha.
func Alpha(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_alpha), nil, x0, x1, x2)
}

// AlphaF32 is teos10.Alpha over rm_teos10_alpha_f32.
func AlphaF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_alpha_f32), nil, x0, x1, x2)
}

// Beta is teos10.Beta over rm_teos10_beta.
func Beta(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_beta), nil, x0, x1, x2)
}

// BetaF32 is teos10.Beta over rm_teos10_beta_f32.
func BetaF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_beta_f32), nil, x0, x1, x2)
}

// SoundSpeed is teos10.SoundSpeed over rm_teos10_sound_speed.
func SoundSpeed(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_sound_speed), nil, x0, x1, x2)
}

// SoundSpeedF32 is teos10.SoundSpeed over rm_teos10_sound_speed_f32.
func SoundSpeedF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_sound_speed_f32), nil, x0, x1, x2)
}

// Sigma0 is teos10.Sigma0 over rm_teos10_sigma0.
func Sigma0(x0, x1 float64) (float64, error) { return call(C.anyfn(C.rm_teos10_sigma0), nil, x0, x1) }

// Sigma0F32 is teos10.Sigma0 over rm_teos10_sigma0_f32.
func Sigma0F32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_sigma0_f32), nil, x0, x1)
}

// EntropyT is teos10.EntropyT over rm_teos10_entropy_t.
func EntropyT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_entropy_t), nil, x0, x1, x2)
}

// EntropyTF32 is teos10.EntropyT over rm_teos10_entropy_t_f32.
func EntropyTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_entropy_t_f32), nil, x0, x1, x2)
}

// EnthalpyT is teos10.EnthalpyT over rm_teos10_enthalpy_t.
func EnthalpyT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_enthalpy_t), nil, x0, x1, x2)
}

// EnthalpyTF32 is teos10.EnthalpyT over rm_teos10_enthalpy_t_f32.
func EnthalpyTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_enthalpy_t_f32), nil, x0, x1, x2)
}

// InternalEnergyT is teos10.InternalEnergyT over rm_teos10_internal_energy_t.
func InternalEnergyT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_internal_energy_t), nil, x0, x1, x2)
}

// InternalEnergyTF32 is teos10.InternalEnergyT over rm_teos10_internal_energy_t_f32.
func InternalEnergyTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_internal_energy_t_f32), nil, x0, x1, x2)
}

// CpT is teos10.CpT over rm_teos10_cp_t.
func CpT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_cp_t), nil, x0, x1, x2)
}

// CpTF32 is teos10.CpT over rm_teos10_cp_t_f32.
func CpTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_cp_t_f32), nil, x0, x1, x2)
}

// ChemPotentialWaterT is teos10.ChemPotentialWaterT over rm_teos10_chem_potential_water_t.
func ChemPotentialWaterT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_chem_potential_water_t), nil, x0, x1, x2)
}

// ChemPotentialWaterTF32 is teos10.ChemPotentialWaterT over rm_teos10_chem_potential_water_t_f32.
func ChemPotentialWaterTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_chem_potential_water_t_f32), nil, x0, x1, x2)
}

// ChemPotentialRelativeT is teos10.ChemPotentialRelativeT over rm_teos10_chem_potential_relative_t.
func ChemPotentialRelativeT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_chem_potential_relative_t), nil, x0, x1, x2)
}

// ChemPotentialRelativeTF32 is teos10.ChemPotentialRelativeT over rm_teos10_chem_potential_relative_t_f32.
func ChemPotentialRelativeTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_chem_potential_relative_t_f32), nil, x0, x1, x2)
}

// DilutionCoefficientT is teos10.DilutionCoefficientT over rm_teos10_dilution_coefficient_t.
func DilutionCoefficientT(x0, x1, x2 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_dilution_coefficient_t), nil, x0, x1, x2)
}

// DilutionCoefficientTF32 is teos10.DilutionCoefficientT over rm_teos10_dilution_coefficient_t_f32.
func DilutionCoefficientTF32(x0, x1, x2 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_dilution_coefficient_t_f32), nil, x0, x1, x2)
}

// TFreezing is teos10.TFreezing over rm_teos10_t_freezing.
func TFreezing(x0, x1 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_t_freezing), nil, x0, x1)
}

// TFreezingF32 is teos10.TFreezing over rm_teos10_t_freezing_f32.
func TFreezingF32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_t_freezing_f32), nil, x0, x1)
}

// CtFreezing is teos10.CtFreezing over rm_teos10_ct_freezing.
func CtFreezing(x0, x1 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_ct_freezing), nil, x0, x1)
}

// CtFreezingF32 is teos10.CtFreezing over rm_teos10_ct_freezing_f32.
func CtFreezingF32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_ct_freezing_f32), nil, x0, x1)
}

// RhoIce is teos10.RhoIce over rm_teos10_rho_ice.
func RhoIce(x0, x1 float64) (float64, error) { return call(C.anyfn(C.rm_teos10_rho_ice), nil, x0, x1) }

// RhoIceF32 is teos10.RhoIce over rm_teos10_rho_ice_f32.
func RhoIceF32(x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_rho_ice_f32), nil, x0, x1)
}

// NSquared is teos10.NSquared over rm_teos10_n_squared.
func NSquared(x0, x1, x2, x3, x4, x5, x6 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_n_squared), nil, x0, x1, x2, x3, x4, x5, x6)
}

// NSquaredF32 is teos10.NSquared over rm_teos10_n_squared_f32.
func NSquaredF32(x0, x1, x2, x3, x4, x5, x6 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_n_squared_f32), nil, x0, x1, x2, x3, x4, x5, x6)
}

// GibbsIce is teos10.GibbsIce over rm_teos10_gibbs_ice.
func GibbsIce(nt, np uint32, x0, x1 float64) (float64, error) {
	return call(C.anyfn(C.rm_teos10_gibbs_ice), []uint32{nt, np}, x0, x1)
}

// GibbsIceF32 is teos10.GibbsIce over rm_teos10_gibbs_ice_f32.
func GibbsIceF32(nt, np uint32, x0, x1 float32) (float32, error) {
	return call(C.anyfn(C.rm_teos10_gibbs_ice_f32), []uint32{nt, np}, x0, x1)
}
