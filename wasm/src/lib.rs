#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    fn sample(name: &str, second: bool) -> f64 {
        let shift = f64::from(u8::from(second));
        match name {
            "sa" | "sa1" | "sa2" | "sp" | "sr" => 35.165_04 + shift,
            "t" | "ct" | "ct1" | "ct2" | "pt" => -1.123_456 + shift,
            "p2" => 1100.123 + shift,
            "p" | "p1" => 1000.123 + shift,
            "grav" => 9.812_345 + shift,
            _ => 0.123_456 + shift,
        }
    }

    #[test]
    fn all_core_bits() {
        scalar_bits::<f64>();
        scalar_bits::<f32>();
        for second in [false, true] {
            profile_bits::<f64>(second);
            profile_bits::<f32>(second);
        }
    }

    fn profile_bits<T: Float>(second: bool) {
        let args = [sample("grav", second), 35.123, 35.234, 35.345,
            -1.123, -1.234, -1.345, 100.123, 200.234, 300.345];
        let values: Vec<_> = args.iter().copied().map(T::from_f64).collect();
        let (mut n2, mut mid) = ([T::ZERO; 2], [T::ZERO; 2]);
        ricemath_teos10::stability::n_squared_profile(&values[1..4], &values[4..7],
            &values[7..10], values[0], &mut n2, &mut mid).unwrap();
        let mut out = vec![123.0];
        call::<T>(37, &args, &mut out).unwrap();
        assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            n2.into_iter().chain(mid).map(|v| v.to_f64().to_bits()).collect::<Vec<_>>());
    }

    fn execute(function: u32, args: &[f64], code: i32) -> RmTeos10ErrorDetail {
        let _ = args_ptr(u32::try_from(args.len()).unwrap());
        STATE.with(|s| { let mut s = s.borrow_mut(); s.args.copy_from_slice(args); s.out = vec![123.0]; });
        assert_eq!(run::<f64>(function), code);
        STATE.with(|s| { let s = s.borrow(); if code != 0 { assert!(s.out.is_empty()); } s.detail })
    }

    #[test]
    fn errors_and_reset() {
        let e = ricemath_teos10::density::rho_t(-1.0, 10.0, 1000.0).unwrap_err();
        assert_eq!(execute(6, &[-1.0, 10.0, 1000.0], 257), fault_of(&e, &["sa", "t", "p"]).detail());
        let e = ricemath_teos10::gibbs::gibbs(2, 1, 0, 35.0, 10.0, 1000.0).unwrap_err();
        assert_eq!(execute(13, &[2.0, 1.0, 0.0, 35.0, 10.0, 1000.0], 1), fault_of(&e, &["ns", "nt", "np", "sa", "t", "p"]).detail());
        for (f, args) in [(38, vec![]), (6, vec![35.0, 10.0]),
            (13, vec![1.5, 0.0, 0.0, 35.0, 10.0, 1000.0]), (37, vec![1.0; 8])] {
            let d = execute(f, &args, 100);
            assert_eq!(d.field, [0; 32]);
            assert_ne!(d.reason[0], 0);
            let Err(Fault::BadCall(reason)) = call::<f64>(f, &args, &mut Vec::new()) else { panic!("bad call expected") };
            assert_eq!(d, bad_detail(reason));
        }
        for order in [-1.0, 256.0, f64::NAN, f64::INFINITY] {
            execute(13, &[order, 0.0, 0.0, 35.0, 10.0, 1000.0], 100);
        }
        for args in [vec![9.81], vec![9.81, 35.0, 10.0, 100.0]] { execute(37, &args, 257); }
        execute(37, &[9.81, -1.0, 35.0, 10.0, 10.0, 100.0, 200.0], 1);
        assert_eq!(execute(6, &[35.0, 10.0, 1000.0], 0), ZERO_DETAIL);
    }

    #[test]
    fn names_and_metadata() {
        let names: Vec<_> = include_str!("../../capi/src/lib.rs").lines()
            .filter(|line| line.starts_with("export!(") || line.starts_with("export_orders!(") || line.starts_with("export_profile!("))
            .map(|line| line.split(", ").nth(1).unwrap().strip_prefix("rm_teos10_").unwrap()).collect();
        assert_eq!(FUNCTION_NAMES.iter().map(|s| s.to_str().unwrap()).collect::<Vec<_>>(), names);
        assert_eq!(rm_teos10_wasm_function_count(), 38);
        assert_eq!(rm_teos10_wasm_function_name(38), 0);
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        assert_eq!(kind_name(257), ricemath_teos10_capi::rm_teos10_error_kind_name(257));
        // SAFETY: the C library returns a static NUL-terminated version string.
        let version = unsafe { CStr::from_ptr(ricemath_teos10_capi::rm_teos10_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_teos10::VERSION);
        assert_eq!(rm_teos10_wasm_version(), address(version.as_ptr()));
        assert_eq!(core::mem::size_of::<RmTeos10ErrorDetail>(), 208);
    }
}
