//! Scratch.
use ricemath_teos10::freezing::*;
#[test]
fn scratch() {
    for p in [0.0, 3000.0] {
        let t = t_freezing(0.0, p).unwrap();
        let ct = ct_freezing(0.0, p).unwrap();
        let slack = 64.0 * f64::EPSILON * (273.15 + ct.abs());
        for d in [1e-13, 1e-12, 1e-11, 1e-10, 1e-8, 1e-6, 1e-4] {
            println!("p {p} d {d} t {:?} ct {:?}", sa_freezing_from_t(t - d, p), sa_freezing_from_ct(ct - slack - d, p));
        }
    }
}
