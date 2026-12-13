//! Mutation-testing row 9: boundary roots of the inverse freezing and density solvers.
use ricemath_teos10::ct_props::{rho, sa_from_rho};
use ricemath_teos10::freezing::{
    ct_freezing, pressure_freezing_ct, sa_freezing_from_ct, sa_freezing_from_t, t_freezing,
};

#[test]
fn probe() {
    for p in [0.0_f64, 100.0, 5000.0] {
        let t = t_freezing(0.0_f64, p).unwrap();
        let ct = ct_freezing(0.0_f64, p).unwrap();
        for k in [1u32, 2, 4, 8, 16, 32, 64, 128, 256, 1000, 100000, 10000000] {
            let tt = f64::from_bits(t.to_bits() + u64::from(k)) ;
            let tt = if t < 0.0 { f64::from_bits(t.to_bits() - u64::from(k)) } else { tt };
            let c2 = if ct < 0.0 { f64::from_bits(ct.to_bits() + u64::from(k)) } else { f64::from_bits(ct.to_bits() - u64::from(k)) };
            let t2 = if t < 0.0 { f64::from_bits(t.to_bits() + u64::from(k)) } else { f64::from_bits(t.to_bits() - u64::from(k)) };
            println!("{p} {k} t_hi {:?} t_lo {:?} ct_lo {:?} pr {:?}", sa_freezing_from_t(tt, p).is_ok(), sa_freezing_from_t(t2, p), sa_freezing_from_ct(c2, p), pressure_freezing_ct(c2, 0.0));
        }
    }
}
