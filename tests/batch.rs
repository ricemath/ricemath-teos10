//! Tests of the batch functions: each lane has the bits or the error of the scalar function.

mod common;

use ricemath_teos10::batch::{
    BatchError, batch_kernel, sa_from_sp_batch, sp_from_sr_batch, sr_from_sp_batch,
};
use ricemath_teos10::salinity::{sa_from_sp, sp_from_sr, sr_from_sp};
use ricemath_teos10::{Error, Float};

type Res<T> = Result<T, Error>;

/// Asserts that two results have the same bits, or the same error.
fn assert_same<T: Float>(batch: Res<T>, scalar: Res<T>, what: &str) {
    match (batch, scalar) {
        (Ok(b), Ok(s)) => assert_eq!(b.to_f64().to_bits(), s.to_f64().to_bits(), "{what}"),
        (b, s) => assert_eq!(b, s, "{what}"),
    }
}

/// Replays the fixture rows of each chosen function through a batch of one lane.
fn fixture_rows<T: Float>() {
    common::replay::<T, _>("sr_from_sp", |_, a| {
        let mut out = [Ok(T::ZERO); 8];
        sr_from_sp_batch(&[a[0]; 8], &mut out).unwrap();
        assert_same(out[0], sr_from_sp(a[0]), "sr_from_sp");
        out[0]
    });
    common::replay::<T, _>("sp_from_sr", |_, a| {
        let mut out = [Ok(T::ZERO); 8];
        sp_from_sr_batch(&[a[0]; 8], &mut out).unwrap();
        assert_same(out[0], sp_from_sr(a[0]), "sp_from_sr");
        out[0]
    });
    common::replay::<T, _>("sa_from_sp", |_, a| {
        let mut out = [Ok(T::ZERO); 8];
        sa_from_sp_batch(&[a[0]; 8], &[a[1]; 8], &mut out).unwrap();
        assert_same(out[0], sa_from_sp(a[0], a[1]), "sa_from_sp");
        out[0]
    });
}

#[test]
fn fixture_rows_f64() {
    fixture_rows::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixture_rows::<f32>();
}

/// Lane counts around the chunk size, with a NaN, an infinity and an invalid input in one lane.
fn lane_counts<T: Float>() {
    for n in [0_usize, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
        let sp: Vec<T> = (0..n)
            .map(|i| T::from_f64(f64::from(u32::try_from(i).unwrap()) * 0.25))
            .collect();
        let mut da: Vec<T> = (0..n)
            .map(|i| T::from_f64(0.001 * f64::from(u32::try_from(i % 7).unwrap())))
            .collect();
        let mut sp_bad = sp.clone();
        if n > 2 {
            sp_bad[n - 1] = T::from_f64(f64::NAN);
            sp_bad[n / 2] = T::from_f64(f64::INFINITY);
            sp_bad[1] = T::from_f64(-1.0);
            da[0] = T::from_f64(f64::NAN);
        }
        let mut out = vec![Ok(T::ZERO); n];
        sr_from_sp_batch(&sp_bad, &mut out).unwrap();
        for i in 0..n {
            assert_same(out[i], sr_from_sp(sp_bad[i]), "sr_from_sp lane");
        }
        sp_from_sr_batch(&sp_bad, &mut out).unwrap();
        for i in 0..n {
            assert_same(out[i], sp_from_sr(sp_bad[i]), "sp_from_sr lane");
        }
        sa_from_sp_batch(&sp_bad, &da, &mut out).unwrap();
        for i in 0..n {
            assert_same(out[i], sa_from_sp(sp_bad[i], da[i]), "sa_from_sp lane");
        }
        if n > 2 {
            assert!(out[n - 1].is_err() && out[n / 2].is_err() && out[1].is_err());
            if n > 5 {
                assert!(out[2].is_ok());
            }
        }
    }
}

#[test]
fn lane_counts_f64() {
    lane_counts::<f64>();
}

#[test]
fn lane_counts_f32() {
    lane_counts::<f32>();
}

/// Each wrong length gives the length error and writes nothing.
#[test]
fn length_errors_write_nothing() {
    let mark: Res<f64> = Ok(-7.0);
    let sp = [1.0_f64, 2.0, 3.0];
    let mut out = [mark; 4];
    let want = Err(BatchError::LengthMismatch {
        expected: 3,
        found: 4,
    });
    assert_eq!(sr_from_sp_batch(&sp, &mut out), want);
    assert_eq!(sp_from_sr_batch(&sp, &mut out), want);
    assert_eq!(sa_from_sp_batch(&sp, &sp, &mut out), want);
    let mut out3 = [mark; 3];
    let short = Err(BatchError::LengthMismatch {
        expected: 3,
        found: 2,
    });
    assert_eq!(sa_from_sp_batch(&sp, &sp[..2], &mut out3), short);
    let mut out2 = [mark; 2];
    assert_eq!(sr_from_sp_batch(&sp, &mut out2), short);
    assert!(out.iter().chain(&out3).chain(&out2).all(|r| *r == mark));
    assert!(
        BatchError::LengthMismatch {
            expected: 3,
            found: 2
        }
        .to_string()
        .contains('2')
    );
}

/// Given ARM64 and simd, when dispatch runs, then it selects NEON unless forced scalar.
#[test]
fn kernel_name() {
    let expected = "scalar";
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let mut expected = expected;
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") && option_env!("RM_TEOS10_FORCE_SCALAR").is_none() {
        expected = "avx2";
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let expected = if option_env!("RM_TEOS10_FORCE_SCALAR").is_none() {
        "neon"
    } else {
        expected
    };
    assert_eq!(batch_kernel(), expected);
}

/// Given IEEE edge values, each vector lane and scalar tail preserves bits and errors.
fn edge_values<T: Float>() {
    let values = [
        T::ZERO,
        -T::ZERO,
        T::from_f64(f64::from_bits(1)),
        T::from_f64(f64::MIN_POSITIVE),
        T::from_f64(f64::from(f32::from_bits(1))),
        T::from_f64(f64::from(f32::MIN_POSITIVE)),
        T::MAX,
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
        T::NAN,
        T::from_f64(-1.0),
        T::from_f64(35.123_456_789),
    ];
    for x in values {
        for delta in values {
            let mut out = [Ok(T::ZERO); 17];
            sr_from_sp_batch(&[x; 17], &mut out).unwrap();
            for lane in out {
                assert_same(lane, sr_from_sp(x), "edge sr");
            }
            sp_from_sr_batch(&[x; 17], &mut out).unwrap();
            for lane in out {
                assert_same(lane, sp_from_sr(x), "edge sp");
            }
            sa_from_sp_batch(&[x; 17], &[delta; 17], &mut out).unwrap();
            for lane in out {
                assert_same(lane, sa_from_sp(x, delta), "edge sa");
            }
        }
    }
    // A product that rounds before addition must not contract to FMA.
    let sp = T::from_f64(35.123_456_789);
    let delta = -(T::from_f64(ricemath_teos10::constants::UPS) * sp);
    let mut out = [Ok(T::ZERO); 8];
    sa_from_sp_batch(&[sp; 8], &[delta; 8], &mut out).unwrap();
    for lane in out {
        assert_same(lane, sa_from_sp(sp, delta), "separate multiply and add");
    }
}

#[test]
fn edge_values_f64() {
    edge_values::<f64>();
}

#[test]
fn edge_values_f32() {
    edge_values::<f32>();
}
