//! Mutation regressions for zero salinity and freezing inverse boundaries.
use ricemath_teos10::freezing::{ct_freezing, sa_freezing_from_ct, sa_freezing_from_t, t_freezing};
use ricemath_teos10::{Float, sa_from_sp, sp_from_sa, sr_from_sp};

fn exact_salinity_cancellation<T: Float>() {
    // Given equal nonzero salinities, when the anomaly cancels the reference
    // salinity, then the conversion succeeds with positive zero.
    for sp in [0.0, 1.0, 35.0] {
        let sp = T::from_f64(sp);
        let reference = sr_from_sp(sp).unwrap();
        assert_eq!(sa_from_sp(sp, -reference).unwrap().to_f64().to_bits(), 0);
        assert_eq!(sp_from_sa(reference, reference).unwrap().to_f64().to_bits(), 0);
    }
}

#[test]
fn cancelling_anomalies_return_zero_f64() {
    exact_salinity_cancellation::<f64>();
}

#[test]
fn cancelling_anomalies_return_zero_f32() {
    exact_salinity_cancellation::<f32>();
}

#[test]
fn probe_zero_freezing_roots() {
    for i in 0..2000 {
        let p = f64::from(i) * 0.5;
        let t = t_freezing(0.0, p).unwrap();
        if let Ok(sa) = sa_freezing_from_t(t, p) {
            if sa == 0.0 {
                eprintln!("zero t {p}");
                break;
            }
        }
    }
    for i in 0..2000 {
        let p = f64::from(i) * 0.5;
        let t = t_freezing(0.0_f32, p as f32).unwrap();
        if let Ok(sa) = sa_freezing_from_t(t, p as f32) {
            if sa == 0.0 {
                eprintln!("zero t f32 {p}");
                break;
            }
        }
    }

}

#[test]
fn probe_density_zero_roots() {
    use ricemath_teos10::ct_props::{rho, sa_from_rho};
    for p in [0.0_f64, 1e3, 1e4, 2e4, 5e4, 1e5, 2e5, 5e5, 1e6] {
        for i in -400..1600 {
            let ct = f64::from(i) * 0.25;
            let Ok(pure) = rho(0.0, ct, p) else { continue; };
            for offset in [1, 2, 3, 4] {
                let target = f64::from_bits(pure.to_bits() + offset);
                if let Ok(sa) = sa_from_rho(target, ct, p) {
                    if sa == 0.0 {
                        panic!("zero density at ct={ct}, p={p}, offset={offset}");
                    }
                }
            }
        }
    }
}

#[test]
fn probe_negative_ct_roots() {
    for i in 0..2000 {
        let p = f64::from(i) * 100.0;
        if let Ok(limit) = ct_freezing(0.0, p) {
            for offset in [1e-10, 1e-6, 0.01, 0.1, 1.0, 10.0, 100.0] {
                if let Ok(sa) = sa_freezing_from_ct(limit - offset, p) {
                    if sa <= 0.0 {
                        panic!("ct root={sa}, p={p}, offset={offset}");
                    }
                }
            }
        }
    }
}
