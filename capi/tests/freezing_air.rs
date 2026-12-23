//! Given air-saturated reference rows, the C exports preserve values, errors and outputs.
use ricemath_teos10::Float;
use ricemath_teos10_capi::{
    rm_teos10_ct_freezing_air, rm_teos10_ct_freezing_air_f32, rm_teos10_t_freezing_air,
    rm_teos10_t_freezing_air_f32,
};

macro_rules! replay {
    ($test:ident, $ty:ty, $file:literal, $t:ident, $ct:ident) => {
        #[test]
        fn $test() {
            let mut rows = 0;
            for line in include_str!($file)
                .lines()
                .filter(|l| !l.starts_with('#'))
                .skip(1)
            {
                let f: Vec<_> = line.split('\t').collect();
                let num = |i: usize| f[i].parse::<f64>().unwrap();
                let mut out: $ty = 123.0;
                let mut detail = core::mem::MaybeUninit::uninit();
                let call = if f[0] == "t_freezing_air" { $t } else { $ct };
                // SAFETY: output and detail point to aligned, disjoint writable storage.
                let code = unsafe {
                    call(
                        <$ty>::from_f64(num(1)),
                        <$ty>::from_f64(num(2)),
                        <$ty>::from_f64(num(3)),
                        &raw mut out,
                        detail.as_mut_ptr(),
                    )
                };
                // SAFETY: each C outcome initializes the supplied detail.
                let detail = unsafe { detail.assume_init() };
                assert_eq!(detail.code, code);
                if f[4] == "-" {
                    assert_eq!(code, 0, "{line}");
                    assert!(
                        (f64::from(out) - num(5)).abs()
                            <= num(7) * f64::from(<$ty>::EPSILON) * num(6),
                        "{line}: {out}"
                    );
                } else {
                    assert_eq!(code & 255, 1, "{line}");
                    assert_eq!(out, 123.0);
                    let field = f[4].strip_prefix("InvalidInput:").unwrap();
                    let position = ["sa", "p", "saturation_fraction"]
                        .iter()
                        .position(|s| *s == field)
                        .unwrap();
                    assert_eq!(code >> 8, i32::try_from(position + 1).unwrap());
                }
                rows += 1;
            }
            assert_eq!(rows, 110);
            // SAFETY: a null output is rejected before evaluation; null detail is allowed.
            assert_eq!(
                // SAFETY: null output is rejected and null detail is allowed.
                unsafe { $t(35.0, 0.0, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) },
                4 + 4 * 256
            );
            // SAFETY: same rejected pointer shape for the Conservative Temperature form.
            assert_eq!(
                // SAFETY: null output is rejected and null detail is allowed.
                unsafe { $ct(35.0, 0.0, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) },
                4 + 4 * 256
            );
        }
    };
}
replay!(
    replay_f64,
    f64,
    "../../tests/data/freezing_air.tsv",
    rm_teos10_t_freezing_air,
    rm_teos10_ct_freezing_air
);
replay!(
    replay_f32,
    f32,
    "../../tests/data/freezing_air_f32.tsv",
    rm_teos10_t_freezing_air_f32,
    rm_teos10_ct_freezing_air_f32
);
