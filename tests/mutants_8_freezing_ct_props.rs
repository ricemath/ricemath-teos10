//! Scratch.
use ricemath_teos10::ct_props::*;
use ricemath_teos10::freezing::*;
#[test]
fn scratch() {
    for p in [0.0_f64, 3000.0] {
        for ct in [-1.0_f64, 5.0, 20.0] {
            let pure: f64 = rho(0.0, ct, p).unwrap();
            for k in 1..6u64 {
                let r = f64::from_bits(pure.to_bits() + k);
                println!("p {p} ct {ct} k {k} {:?}", sa_from_rho(r, ct, p));
            }
        }
        let t: f64 = t_freezing(0.0, p).unwrap();
        for d in [1e-3, 1e-2, 0.1] {
            println!("p {p} d {d} t {:?}", sa_freezing_from_t(t - d, p));
        }
        for q in [0.0, 10.0, 1000.0, 5000.0] {
            let a = ct_freezing_first_derivatives(0.0, q).unwrap();
            let b = ct_freezing_first_derivatives(1e-12, q).unwrap();
            println!("q {q} {:?} {:?}", a, b);
        }
    }
}
