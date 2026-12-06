//! Mutation regressions for zero salinity and freezing inverse boundaries.
use ricemath_teos10::{Error, Float, sa_from_sp, sp_from_sa, sr_from_sp};

fn exact_salinity_cancellation<T: Float>() {
    // Given equal nonzero salinities, when the anomaly cancels the reference
    // salinity, then the conversion succeeds with positive zero.
    for sp in [0.0, 1.0, 35.0] {
        let sp = T::from_f64(sp);
        let reference = sr_from_sp(sp).unwrap();
        assert_eq!(sa_from_sp(sp, -reference).unwrap().to_f64().to_bits(), 0);
        assert_eq!(
            sp_from_sa(reference, reference).unwrap().to_f64().to_bits(),
            0
        );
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

fn signed_zero_and_negative_residual<T: Float>() {
    // Given negative zero and a zero anomaly, when converted, then the zero's
    // sign survives; the next negative representable anomaly has no value.
    let negative_zero = -T::ZERO;
    assert_eq!(
        sa_from_sp(negative_zero, negative_zero)
            .unwrap()
            .to_f64()
            .to_bits(),
        (-0.0_f64).to_bits()
    );
    assert_eq!(
        sp_from_sa(negative_zero, T::ZERO)
            .unwrap()
            .to_f64()
            .to_bits(),
        (-0.0_f64).to_bits()
    );
    let smallest = if T::MANTISSA_DIGITS == 24 {
        T::from_f64(f64::from(f32::from_bits(1)))
    } else {
        T::from_f64(f64::from_bits(1))
    };
    assert_eq!(
        sa_from_sp(T::ZERO, -smallest),
        Err(Error::NoValue {
            reason: "the Absolute Salinity is below 0"
        })
    );
    assert_eq!(
        sp_from_sa(T::ZERO, smallest),
        Err(Error::NoValue {
            reason: "sa minus delta_sa is below 0"
        })
    );
}

#[test]
fn signed_zero_and_negative_residual_f64() {
    signed_zero_and_negative_residual::<f64>();
}

#[test]
fn signed_zero_and_negative_residual_f32() {
    signed_zero_and_negative_residual::<f32>();
}
