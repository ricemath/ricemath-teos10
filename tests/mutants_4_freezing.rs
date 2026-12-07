//! scratch
use ricemath_teos10::freezing::{ct_freezing, pressure_freezing_ct, sa_freezing_from_ct, sa_freezing_from_t, t_freezing};
#[test]
fn scratch() {
    for p in [0.0f64, 100.0, 1000.0, 5000.0, 10000.0] {
        let tf = t_freezing(0.0, p).unwrap();
        let mut t = tf;
        for _ in 0..6 { println!("t p={p} t={t:e} {:?}", sa_freezing_from_t(t, p)); t = libm::nextafter(t, -1e9); }
        let tf = t_freezing(0.0f32, p as f32).unwrap();
        let mut t = tf;
        for _ in 0..4 { println!("t32 p={p} t={t:e} {:?}", sa_freezing_from_t(t, p as f32)); t = libm::nextafterf(t, -1e9); }
        let l = ct_freezing(0.0, p).unwrap();
        for k in [60.0, 64.0, 66.0, 70.0, 100.0] { let c = l - k * f64::EPSILON * (273.15 + l.abs()); println!("ct p={p} k={k} {:?}", sa_freezing_from_ct(c, p)); }
        let l = ct_freezing(p / 300.0, 0.0).unwrap();
        for k in [60.0, 64.0, 66.0, 70.0, 100.0] { let c = l - k * f64::EPSILON * (273.15 + l.abs()); println!("pc sa={} k={k} {:?}", p/300.0, pressure_freezing_ct(p / 300.0, c)); }
    }
}
