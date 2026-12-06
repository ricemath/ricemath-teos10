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
fn probe_zero_in_situ_root() {
    for i in 0..200000 {
        let p = f64::from(i) * 0.125;
        if let Ok(t) = t_freezing(0.0, p) {
            if let Ok(sa) = sa_freezing_from_t(t, p) {
                if sa == 0.0 { panic!("zero t p={p}"); }
            }
        }
        let p = p as f32;
        if let Ok(t) = t_freezing(0.0_f32, p) {
            if let Ok(sa) = sa_freezing_from_t(t, p) {
                if sa == 0.0 { panic!("zero t f32 p={p}"); }
            }
        }
    }
}

#[test]
fn probe_negative_ct_root() {
    for i in 0..2000 {
        let p = f64::from(i) * 100.0;
        if let Ok(limit) = ct_freezing(0.0, p) {
            let slack = 64.0 * f64::EPSILON * (273.15 + limit.abs());
            for offset in [slack * 4.0, 1e-6, 0.01, 0.1, 1.0, 10.0, 100.0, 1000.0] {
                if offset <= slack * 2.0 { continue; }
                if let Ok(sa) = sa_freezing_from_ct(limit - offset, p) {
                    if sa <= 0.0 { panic!("ct root={sa}, p={p}, offset={offset}"); }
                }
            }
        }
    }
}

#[test]
fn probe_density_zero_root() {
    use ricemath_teos10::ct_props::{rho, sa_from_rho};
    for i in 0..200000 {
        let ct = f64::from((i * 7919) % 100003) / 125.0 - 100.0;
        let p = f64::from((i * 3571) % 100019) * 2.0;
        let Ok(pure) = rho(0.0, ct, p) else { continue; };
        for offset in [1, 2, 3] {
            let target = f64::from_bits(pure.to_bits() + offset);
            if let Ok(sa) = sa_from_rho(target, ct, p) {
                if sa == 0.0 { panic!("zero density ct={ct}, p={p}, offset={offset}"); }
            }
        }
    }
}

#[test]
fn probe_positive_freezing_slope() {
    use ricemath_teos10::freezing::ct_freezing_first_derivatives;
    for i in 0..20000 {
        let p = 35000.0 + f64::from(i) * 10.0;
        let Ok([ds, _]) = ct_freezing_first_derivatives(0.0, p) else { continue; };
        if ds <= 0.0 { continue; }
        let Ok(limit) = ct_freezing(0.0, p) else { continue; };
        let Ok(start) = ct_freezing(35.16504, p) else { continue; };
        let Ok([slope, _]) = ct_freezing_first_derivatives(35.16504, p) else { continue; };
        for v in [0.001, 1.0, 35.0, 100.0, 1000.0, 10000.0] {
            let ct = start - (35.16504 + v) * slope;
            if ct >= limit { continue; }
            if let Ok(sa) = sa_freezing_from_ct(ct, p) {
                if sa <= 0.0 { panic!("nonpositive ct root={sa}, ct={ct}, p={p}"); }
            }
        }
    }
}
