//! scratch search
use ricemath_teos10::ct_props::{rho, sa_from_rho};
use ricemath_teos10::freezing::*;
use ricemath_teos10::Float;

fn from_t<T: Float>(name: &str) {
    let mut odd = 0;
    let mut least = f64::MAX;
    for i in 0..200_000u32 {
        let p = T::from_f64(f64::from(i) * 0.0537);
        let mut t = t_freezing(T::ZERO, p).unwrap();
        for k in 0..3 {
            match sa_freezing_from_t(t, p).map(Float::to_f64) {
                Ok(v) if v > 0.0 => least = least.min(v),
                r => {
                    odd += 1;
                    if odd < 8 {
                        println!("{} t p={} k={} {:?}", name, i, k, r)
                    }
                }
            }
            t = t - T::from_f64(t.to_f64().abs().max(1e-3)) * T::EPSILON;
        }
    }
    println!("{} odd {} least {:e}", name, odd, least);
}

#[test]
fn search() {
    from_t::<f64>("f64");
    from_t::<f32>("f32");
    let (mut found, mut neg) = (0, 0);
    let mut least = f64::MAX;
    for i in 0..20_000u32 {
        let ct = -2.0 + f64::from(i) * 0.0021;
        for p in [0.0, 100.0, 1000.0, 5000.0] {
            let pure = rho(0.0, ct, p).unwrap();
            for k in 1..4u64 {
                let d = f64::from_bits(pure.to_bits() + k);
                match sa_from_rho(d, ct, p) {
                    Ok(v) if v == 0.0 => {
                        found += 1;
                        if found < 6 {
                            println!("rho zero {} {} {} {:?}", ct, p, k, v)
                        }
                    }
                    Ok(v) => least = least.min(v),
                    Err(_) => neg += 1,
                }
            }
        }
    }
    println!("rho zeros {} neg {} least {:e}", found, neg, least);
}
