//! Stateless C interface tests.
#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! precision_tests {
        ($module:ident, $ty:ty, $sr_from_sp:ident, $sp_from_sr:ident, $sa_from_sp:ident, $sp_from_sa:ident, $pt_from_t:ident, $pt0_from_t:ident, $rho_t:ident, $specvol_t:ident, $alpha_wrt_t:ident, $beta_const_t:ident, $kappa_t:ident, $kappa_const_t:ident, $sound_speed_t:ident, $gibbs:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn core_bits() {
                    macro_rules! check {
                        ($ffi:ident, $path:path, $($arg:expr),+) => {{
                            let mut out: $ty = 123.0;
                            // SAFETY: out is aligned and writable for one value.
                            let code = unsafe { $ffi($($arg),+, &raw mut out) };
                            assert_eq!(code, RM_TEOS10_OK);
                            assert_eq!(out.to_bits(), $path($($arg),+).unwrap().to_bits());
                        }};
                    }
                    check!($sr_from_sp, ricemath_teos10::salinity::sr_from_sp, 35.0);
                    check!($sp_from_sr, ricemath_teos10::salinity::sp_from_sr, 35.165_04);
                    check!($sa_from_sp, ricemath_teos10::salinity::sa_from_sp, 35.0, 0.0);
                    check!($sp_from_sa, ricemath_teos10::salinity::sp_from_sa, 35.165_04, 0.001);
                    for (sa, t, p) in [(35.165_04, 10.0, 1000.0), (5.0, -1.0, 0.0)] {
                        check!($pt0_from_t, ricemath_teos10::potential::pt0_from_t, sa, t, p);
                        check!($rho_t, ricemath_teos10::density::rho_t, sa, t, p);
                        check!($specvol_t, ricemath_teos10::density::specvol_t, sa, t, p);
                        check!($alpha_wrt_t, ricemath_teos10::density::alpha_wrt_t, sa, t, p);
                        check!($beta_const_t, ricemath_teos10::density::beta_const_t, sa, t, p);
                        check!($kappa_t, ricemath_teos10::density::kappa_t, sa, t, p);
                        check!($kappa_const_t, ricemath_teos10::density::kappa_const_t, sa, t, p);
                        check!($sound_speed_t, ricemath_teos10::density::sound_speed_t, sa, t, p);
                        for p_ref in [0.0, 1000.0] {
                            check!($pt_from_t, ricemath_teos10::potential::pt_from_t, sa, t, p, p_ref);
                        }
                    }
                    for (ns, nt, np) in [(0,0,0), (1,0,0), (0,1,0), (0,0,1), (0,2,0), (1,1,0), (0,1,1)] {
                        check!($gibbs, ricemath_teos10::gibbs::gibbs, ns, nt, np, 35.165_04, 10.0, 1000.0);
                    }
                }

                #[test]
                fn errors_preserve_output() {
                    let mut out: $ty = 123.0;
                    macro_rules! failed {
                        ($code:expr, $ffi:ident, $($arg:expr),+) => {{
                            // SAFETY: out is aligned and writable for one value.
                            assert_eq!(unsafe { $ffi($($arg),+, &raw mut out) }, $code);
                            assert_eq!(out.to_bits(), { let marker: $ty = 123.0; marker.to_bits() });
                        }};
                    }
                    failed!(257, $rho_t, -1.0, 10.0, 1000.0);
                    failed!(769, $rho_t, 35.0, 10.0, <$ty>::NAN);
                    failed!(1, $gibbs, 2, 1, 0, 35.0, 10.0, 1000.0);
                    failed!(2, $sa_from_sp, 0.0, -0.01);
                }

                #[test]
                fn null_output() {
                    // SAFETY: null output is explicitly accepted by the C boundary.
                    assert_eq!(unsafe { $rho_t(35.0, 10.0, 1000.0, core::ptr::null_mut()) }, 1028);
                    // SAFETY: null output is explicitly accepted by the C boundary.
                    assert_eq!(unsafe { $sr_from_sp(35.0, core::ptr::null_mut()) }, 516);
                    // SAFETY: null output is explicitly accepted by the C boundary.
                    assert_eq!(unsafe { $gibbs(0, 0, 0, 35.0, 10.0, 1000.0, core::ptr::null_mut()) }, 1796);
                }
            }
        };
    }
    precision_tests!(f64_tests, f64, rm_teos10_sr_from_sp, rm_teos10_sp_from_sr, rm_teos10_sa_from_sp, rm_teos10_sp_from_sa, rm_teos10_pt_from_t, rm_teos10_pt0_from_t, rm_teos10_rho_t, rm_teos10_specvol_t, rm_teos10_alpha_wrt_t, rm_teos10_beta_const_t, rm_teos10_kappa_t, rm_teos10_kappa_const_t, rm_teos10_sound_speed_t, rm_teos10_gibbs);
    precision_tests!(f32_tests, f32, rm_teos10_sr_from_sp_f32, rm_teos10_sp_from_sr_f32, rm_teos10_sa_from_sp_f32, rm_teos10_sp_from_sa_f32, rm_teos10_pt_from_t_f32, rm_teos10_pt0_from_t_f32, rm_teos10_rho_t_f32, rm_teos10_specvol_t_f32, rm_teos10_alpha_wrt_t_f32, rm_teos10_beta_const_t_f32, rm_teos10_kappa_t_f32, rm_teos10_kappa_const_t_f32, rm_teos10_sound_speed_t_f32, rm_teos10_gibbs_f32);

    #[test]
    fn error_encoding() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &["x"]), 3);
        assert_eq!(error_code(&Error::InvalidInput { name: "other", reason: "r" }, &["x"]), 1);
        assert_eq!(error_code(&Error::InvalidInput { name: "x", reason: "r" }, &["a", "x"]), 513);
        assert_eq!(rm_teos10_error_kind(769), 1);
    }

    #[test]
    fn static_strings() {
        for (code, expected) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"no_convergence"), (4, c"null_pointer"), (5, c"panic"), (6, c"unknown_error"), (99, c"unknown"), (7, c"unknown"), (769, c"invalid_input")] {
            // SAFETY: the function returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_teos10_error_kind_name(code)) }, expected);
        }
        // SAFETY: the function returns a static NUL-terminated version string.
        let version = unsafe { CStr::from_ptr(rm_teos10_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_teos10::VERSION);
    }
}
