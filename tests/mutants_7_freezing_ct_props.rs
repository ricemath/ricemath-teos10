//! scratch search
use ricemath_teos10::ct_props::{rho, sa_from_rho};
use ricemath_teos10::freezing::*;
use ricemath_teos10::{Error, Float};

fn from_t<T: Float>(name: &str) {
    let (mut z, mut n) = (0, 0);
    for i in 0..40_000u32 {
        let p = T::from_f64(f64::from(i) * 0.25);
        let t = t_freezing(T::ZERO, p).unwrap();
        match sa_freezing_from_t(t, p) {
            Ok(v) if v == T::ZERO => {
                z += 1;
                if z < 4 {
                    println!("{} t zero p={}", name, i)
                }
            }
            Err(Error::NoValue { reason }) => {
                n += 1;
                if n < 4 {
                    println!("{} t neg p={} {}", name, i, reason)
                }
            }
            _ => (),
        }
        if i % 20 != 0 {
            continue;
        }
        let c = ct_freezing(T::ZERO, p).unwrap();
        let slack = T::from_f64(64.0) * T::EPSILON * (T::from_f64(273.15) + c.abs());
        let mut x = c - slack;
        for _ in 0..3 {
            x = x - T::from_f64(x.to_f64().abs().max(1e-3)) * T::EPSILON;
            match sa_freezing_from_ct(x, p) {
                Ok(v) if v > T::ZERO => (),
                r => println!("{} ct {} {:?}", name, i, r.map(Float::to_f64)),
            }
        }
    }
    println!("{} zeros {} neg {}", name, z, n);
}

#[test]
fn search() {
    from_t::<f64>("f64");
    from_t::<f32>("f32");
    let mut found = 0;
    for i in 0..340u32 {
        let ct = -2.0 + f64::from(i) * 0.125;
        for p in [0.0, 10.0, 100.0, 500.0, 1000.0, 5000.0, 10000.0] {
            let pure = rho(0.0, ct, p).unwrap();
            for k in 1..40u64 {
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
