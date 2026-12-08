//! scratch search
use ricemath_teos10::ct_props::{rho, sa_from_rho};
use ricemath_teos10::freezing::*;
use ricemath_teos10::{Error, Float};

fn from_t<T: Float>(name: &str) {
    let (mut z, mut n, mut ok) = (0, 0, 0);
    let mut least = f64::MAX;
    for i in 0..4_000u32 {
        let p = T::from_f64(f64::from(i) * 2.537);
        let lim = t_freezing(T::ZERO, p).unwrap();
        for k in 0..300 {
            let d = T::EPSILON.to_f64() * 10.0 * 1.06_f64.powi(k);
            match sa_freezing_from_t(lim - T::from_f64(d), p) {
                Ok(v) if v.to_f64() > 0.0 => {
                    ok += 1;
                    least = least.min(v.to_f64())
                }
                Ok(v) => {
                    z += 1;
                    if z < 8 {
                        println!("{} t i={} k={} {:?}", name, i, k, v.to_f64())
                    }
                }
                Err(Error::NoValue { .. }) => {
                    n += 1;
                    if n < 8 {
                        println!("{} neg i={} k={}", name, i, k)
                    }
                }
                _ => (),
            }
        }
    }
    println!("{} le0 {} neg {} ok {} least {:e}", name, z, n, ok, least);
}

#[test]
fn search() {
    from_t::<f32>("f32");
    from_t::<f64>("f64");
    let mut found = 0;
    for i in 0..3_000u32 {
        let ct = -6.0 + f64::from(i) * 0.0317;
        for p in [0.0, 3.0, 300.0, 2000.0, 8000.0, 20000.0, 50000.0] {
            let Ok(pure) = rho(0.0, ct, p) else { continue };
            for k in 1..60u64 {
                let d = f64::from_bits(pure.to_bits() + k);
                if let Ok(v) = sa_from_rho(d, ct, p) {
                    if v == 0.0 {
                        found += 1;
                        if found < 6 {
                            println!("rho zero {} {} {} {:?}", ct, p, k, v)
                        }
                    }
                }
            }
        }
    }
    println!("rho zeros {}", found);
}
