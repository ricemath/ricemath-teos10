//! scratch search
use ricemath_teos10::ct_props::{rho, sa_from_rho};

#[test]
fn search() {
    let mut found = 0;
    for i in 0..1_500u32 {
        let ct = -6.0 + f64::from(i) * 0.0634;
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
