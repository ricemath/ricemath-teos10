//! The C functions of the geostrophy and frazil modules give the bits of the Rust functions.
use ricemath_teos10::{frazil, geostrophy};
use ricemath_teos10_capi::{self as capi, RmTeos10ErrorDetail};

type TestResult<T> = Result<T, Box<dyn core::error::Error>>;

fn clean() -> RmTeos10ErrorDetail {
    // SAFETY-free: a plain zeroed record built field by field.
    RmTeos10ErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

macro_rules! checks {
    ($( $ty:ident, $name:ident, $coriolis:ident, $vel:ident, $dyn_h:ident, $mont:ident,
        $ratios:ident, $props:ident, $pot:ident; )+) => {$(
        #[test]
        fn $name() -> TestResult<()> {
            let (sa, ct, p): ([$ty; 3], [$ty; 3], [$ty; 3]) =
                ([35.0, 34.9, 34.8], [10.0, 6.0, 3.0], [0.0, 500.0, 1000.0]);
            let mut det = clean();
            // scalar
            let marker: $ty = -12345.5;
            let mut out: $ty = marker;
            // SAFETY: `out` and `det` are valid for one write.
            let code = unsafe { capi::$coriolis(30.0, &raw mut out, &raw mut det) };
            assert_eq!(code, 0);
            assert_eq!(out.to_bits(), geostrophy::coriolis::<$ty>(30.0)?.to_bits());
            // SAFETY: as above.
            let code = unsafe { capi::$vel(10.0, 9.0, 50_000.0, 30.0, &raw mut out, &raw mut det) };
            assert_eq!(code, 0);
            assert_eq!(out.to_bits(),
                geostrophy::geostrophic_velocity::<$ty>(10.0, 9.0, 50_000.0, 30.0)?.to_bits());
            // error: the latitude is the fourth argument, position 4 -> 4 * 256
            out = marker;
            // SAFETY: as above.
            let code = unsafe { capi::$vel(10.0, 9.0, 50_000.0, 95.0, &raw mut out, &raw mut det) };
            assert_eq!(code & 255, 1);
            assert_eq!(code >> 8, 4);
            assert_eq!(out.to_bits(), marker.to_bits());
            // profiles
            type CFn = unsafe extern "C" fn(*const $ty, *const $ty, *const $ty, usize,
                $ty, *mut $ty, *mut RmTeos10ErrorDetail) -> i32;
            type RFn = fn(&[$ty], &[$ty], &[$ty], $ty, &mut [$ty]) -> Result<(), ricemath_teos10::Error>;
            let pairs: [(CFn, RFn); 2] = [
                (capi::$dyn_h, geostrophy::geo_strf_dyn_height_trapz::<$ty>),
                (capi::$mont, geostrophy::geo_strf_montgomery_trapz::<$ty>),
            ];
            for (c_fn, rust_fn) in pairs {
                let mut want = [marker; 3];
                rust_fn(&sa, &ct, &p, 500.0, &mut want)?;
                let mut got = [marker; 3];
                // SAFETY: three readable inputs, three writable outputs.
                let code = unsafe { c_fn(sa.as_ptr(), ct.as_ptr(), p.as_ptr(), 3, 500.0,
                    got.as_mut_ptr(), &raw mut det) };
                assert_eq!(code, 0);
                assert_eq!(got.map(<$ty>::to_bits), want.map(<$ty>::to_bits));
                // a null pointer is refused and writes nothing
                got = [marker; 3];
                // SAFETY: the null input is checked before use.
                let code = unsafe { c_fn(core::ptr::null(), ct.as_ptr(), p.as_ptr(), 3, 500.0,
                    got.as_mut_ptr(), core::ptr::null_mut()) };
                assert_eq!(code & 255, 4);
                assert_eq!(got.map(<$ty>::to_bits), [marker.to_bits(); 3]);
                // a bad input is an error with the same kind as Rust
                let bad = [35.0, -1.0, 34.8];
                let e = rust_fn(&bad, &ct, &p, 500.0, &mut want).err().ok_or("error expected")?;
                // SAFETY: as above.
                let code = unsafe { c_fn(bad.as_ptr(), ct.as_ptr(), p.as_ptr(), 3, 500.0,
                    got.as_mut_ptr(), &raw mut det) };
                assert_eq!(code & 255, capi::error_code(&e, &[]) & 255);
                assert_eq!(code, det.code);
            }
            // frazil
            let mut triple = [marker; 3];
            let want = frazil::frazil_ratios_adiabatic::<$ty>(35.0, 500.0, 0.01)?;
            // SAFETY: `triple` holds three values.
            let code = unsafe { capi::$ratios(35.0, 500.0, 0.01, triple.as_mut_ptr(), &raw mut det) };
            assert_eq!(code, 0);
            assert_eq!(triple.map(<$ty>::to_bits), [want.0.to_bits(), want.1.to_bits(), want.2.to_bits()]);
            let want = frazil::frazil_properties::<$ty>(35.0, -20_000.0, 500.0)?;
            // SAFETY: as above.
            let code = unsafe { capi::$props(35.0, -20_000.0, 500.0, triple.as_mut_ptr(), &raw mut det) };
            assert_eq!(code, 0);
            assert_eq!(triple.map(<$ty>::to_bits), [want.0.to_bits(), want.1.to_bits(), want.2.to_bits()]);
            let want = frazil::frazil_properties_potential::<$ty>(35.0, -20_000.0, 500.0)?;
            // SAFETY: as above.
            let code = unsafe { capi::$pot(35.0, -20_000.0, 500.0, triple.as_mut_ptr(), &raw mut det) };
            assert_eq!(code, 0);
            assert_eq!(triple.map(<$ty>::to_bits), [want.0.to_bits(), want.1.to_bits(), want.2.to_bits()]);
            Ok(())
        } )+};
}

checks!(
    f64, geo_frazil_f64, rm_teos10_coriolis, rm_teos10_geostrophic_velocity,
    rm_teos10_geo_strf_dyn_height_trapz, rm_teos10_geo_strf_montgomery_trapz,
    rm_teos10_frazil_ratios_adiabatic, rm_teos10_frazil_properties,
    rm_teos10_frazil_properties_potential;
    f32, geo_frazil_f32, rm_teos10_coriolis_f32, rm_teos10_geostrophic_velocity_f32,
    rm_teos10_geo_strf_dyn_height_trapz_f32, rm_teos10_geo_strf_montgomery_trapz_f32,
    rm_teos10_frazil_ratios_adiabatic_f32, rm_teos10_frazil_properties_f32,
    rm_teos10_frazil_properties_potential_f32;
);
