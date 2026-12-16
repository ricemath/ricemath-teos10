//! Replay every scalar C fixture against the Rust core, including error details.

use core::ptr;
use core::str::FromStr;
use ricemath_teos10::{Error, Float};
use ricemath_teos10_capi::{self as capi, RmTeos10ErrorDetail};
use std::collections::BTreeMap;
use std::io::Write;

type TestResult<T> = Result<T, Box<dyn core::error::Error>>;

trait Replay: Float + FromStr {
    fn bits(self) -> u64;
    fn null_outputs();
    fn row(function: &str, variant: &str, args: &[Self], error: &str) -> TestResult<Vec<String>>;
}

macro_rules! functions {
    ($( $module:ident::$function:ident, $c64:ident, $c32:ident,
        [$($order:ident),*], [$($arg:ident),+], $rows:literal / $errors:literal; )+) => {
        const COUNTS: &[(&str, usize, usize)] = &[
            $((stringify!($function), $rows, $errors)),+
        ];
        functions!(@impl f64, $($module::$function, $c64, $c32,
            [$($order),*], [$($arg),+];)+);
        functions!(@impl f32, $($module::$function, $c64, $c32,
            [$($order),*], [$($arg),+];)+);
    };
    (@impl $ty:ident, $( $module:ident::$function:ident, $c64:ident, $c32:ident,
        [$($order:ident),*], [$($arg:ident),+]; )+) => {
        impl Replay for $ty {
            fn bits(self) -> u64 { u64::from(self.to_bits()) }
            fn null_outputs() {
                $(
                    $(let $order = 0;)*
                    $(let $arg: Self = 1.0;)+
                    let inputs = &[$(stringify!($order),)* $(stringify!($arg)),+];
                    let code = 4 + 256 * (i32::try_from(inputs.len()).unwrap_or(0) + 1);
                    let mut actual = detail(85);
                    // SAFETY: the null output is rejected before any input is evaluated.
                    let got = unsafe { functions!(@call $ty, $c64, $c32,
                        ($($order,)* $($arg,)+ ptr::null_mut(), &raw mut actual)) };
                    assert_eq!(got, code, stringify!($function));
                    assert_eq!(actual, null_detail(code, "out"));
                    // SAFETY: null output and optional null detail are accepted pointer shapes.
                    assert_eq!(unsafe { functions!(@call $ty, $c64, $c32,
                        ($($order,)* $($arg,)+ ptr::null_mut(), ptr::null_mut())) }, code);
                )+
            }
            fn row(function: &str, variant: &str, args: &[Self], error: &str) -> TestResult<Vec<String>> {
                match function {
                    $(stringify!($function) => {
                        let mut values = args.iter().copied();
                        $(let $arg = values.next().ok_or("missing argument")?;)+
                        assert!(values.next().is_none(), "extra arguments: {function}");
                        let mut orders = variant.split(',');
                        $(let $order = orders.next().ok_or("missing order")?.parse::<u32>()?;)*
                        assert!(variant == "-" || orders.next().is_none(), "extra orders");
                        let inputs = &[$(stringify!($order),)* $(stringify!($arg)),+];
                        let core = ricemath_teos10::$module::$function($($order,)* $($arg),+);
                        compare(core, error, inputs, |out, detail| {
                            // SAFETY: compare supplies disjoint, aligned writable outputs or null detail.
                            unsafe { functions!(@call $ty, $c64, $c32,
                                ($($order,)* $($arg,)+ out, detail)) }
                        })
                    },)+
                    _ => Err(format!("unknown function {function}").into()),
                }
            }
        }
    };
    (@call f64, $c64:ident, $c32:ident, ($($arg:expr),+)) => { capi::$c64($($arg),+) };
    (@call f32, $c64:ident, $c32:ident, ($($arg:expr),+)) => { capi::$c32($($arg),+) };
}

functions! {
    gibbs::gibbs, rm_teos10_gibbs, rm_teos10_gibbs_f32, [ns, nt, np], [sa, t, p], 1180 / 36;
    potential::pt_from_t, rm_teos10_pt_from_t, rm_teos10_pt_from_t_f32, [], [sa, t, p, p_ref], 256 / 8;
    potential::pt0_from_t, rm_teos10_pt0_from_t, rm_teos10_pt0_from_t_f32, [], [sa, t, p], 130 / 6;
    density::rho_t, rm_teos10_rho_t, rm_teos10_rho_t_f32, [], [sa, t, p], 130 / 6;
    density::specvol_t, rm_teos10_specvol_t, rm_teos10_specvol_t_f32, [], [sa, t, p], 130 / 6;
    density::alpha_wrt_t, rm_teos10_alpha_wrt_t, rm_teos10_alpha_wrt_t_f32, [], [sa, t, p], 130 / 6;
    density::beta_const_t, rm_teos10_beta_const_t, rm_teos10_beta_const_t_f32, [], [sa, t, p], 107 / 7;
    density::kappa_t, rm_teos10_kappa_t, rm_teos10_kappa_t_f32, [], [sa, t, p], 130 / 6;
    density::kappa_const_t, rm_teos10_kappa_const_t, rm_teos10_kappa_const_t_f32, [], [sa, t, p], 130 / 6;
    density::sound_speed_t, rm_teos10_sound_speed_t, rm_teos10_sound_speed_t_f32, [], [sa, t, p], 130 / 6;
    energy::entropy_t, rm_teos10_entropy_t, rm_teos10_entropy_t_f32, [], [sa, t, p], 130 / 6;
    energy::enthalpy_t, rm_teos10_enthalpy_t, rm_teos10_enthalpy_t_f32, [], [sa, t, p], 130 / 6;
    energy::internal_energy_t, rm_teos10_internal_energy_t, rm_teos10_internal_energy_t_f32, [], [sa, t, p], 130 / 6;
    energy::cp_t, rm_teos10_cp_t, rm_teos10_cp_t_f32, [], [sa, t, p], 130 / 6;
    chemical::chem_potential_water_t, rm_teos10_chem_potential_water_t, rm_teos10_chem_potential_water_t_f32, [], [sa, t, p], 130 / 6;
    chemical::chem_potential_relative_t, rm_teos10_chem_potential_relative_t, rm_teos10_chem_potential_relative_t_f32, [], [sa, t, p], 107 / 7;
    chemical::dilution_coefficient_t, rm_teos10_dilution_coefficient_t, rm_teos10_dilution_coefficient_t_f32, [], [sa, t, p], 107 / 7;
    conservative::pot_enthalpy_from_pt, rm_teos10_pot_enthalpy_from_pt, rm_teos10_pot_enthalpy_from_pt_f32, [], [sa, pt], 29 / 4;
    conservative::ct_from_pt, rm_teos10_ct_from_pt, rm_teos10_ct_from_pt_f32, [], [sa, pt], 29 / 4;
    conservative::pt_from_ct, rm_teos10_pt_from_ct, rm_teos10_pt_from_ct_f32, [], [sa, ct], 29 / 4;
    conservative::ct_from_t, rm_teos10_ct_from_t, rm_teos10_ct_from_t_f32, [], [sa, t, p], 70 / 6;
    conservative::t_from_ct, rm_teos10_t_from_ct, rm_teos10_t_from_ct_f32, [], [sa, ct, p], 70 / 6;
    ct_props::rho, rm_teos10_rho, rm_teos10_rho_f32, [], [sa, ct, p], 70 / 6;
    ct_props::specvol, rm_teos10_specvol, rm_teos10_specvol_f32, [], [sa, ct, p], 70 / 6;
    ct_props::alpha, rm_teos10_alpha, rm_teos10_alpha_f32, [], [sa, ct, p], 70 / 6;
    ct_props::beta, rm_teos10_beta, rm_teos10_beta_f32, [], [sa, ct, p], 55 / 7;
    ct_props::sound_speed, rm_teos10_sound_speed, rm_teos10_sound_speed_f32, [], [sa, ct, p], 70 / 6;
    ct_props::sigma0, rm_teos10_sigma0, rm_teos10_sigma0_f32, [], [sa, ct], 20 / 4;
    freezing::t_freezing, rm_teos10_t_freezing, rm_teos10_t_freezing_f32, [], [sa, p], 20 / 4;
    freezing::ct_freezing, rm_teos10_ct_freezing, rm_teos10_ct_freezing_f32, [], [sa, p], 20 / 4;
    ice::gibbs_ice, rm_teos10_gibbs_ice, rm_teos10_gibbs_ice_f32, [nt, np], [t, p], 102 / 6;
    ice::rho_ice, rm_teos10_rho_ice, rm_teos10_rho_ice_f32, [], [t, p], 20 / 4;
    ice::entropy_ice, rm_teos10_entropy_ice, rm_teos10_entropy_ice_f32, [], [t, p], 29 / 5;
    ice::enthalpy_ice, rm_teos10_enthalpy_ice, rm_teos10_enthalpy_ice_f32, [], [t, p], 29 / 5;
    ice::internal_energy_ice, rm_teos10_internal_energy_ice, rm_teos10_internal_energy_ice_f32, [], [t, p], 29 / 5;
    ice::cp_ice, rm_teos10_cp_ice, rm_teos10_cp_ice_f32, [], [t, p], 29 / 5;
    ice::specvol_ice, rm_teos10_specvol_ice, rm_teos10_specvol_ice_f32, [], [t, p], 29 / 5;
    ice::alpha_wrt_t_ice, rm_teos10_alpha_wrt_t_ice, rm_teos10_alpha_wrt_t_ice_f32, [], [t, p], 29 / 5;
    ice::kappa_t_ice, rm_teos10_kappa_t_ice, rm_teos10_kappa_t_ice_f32, [], [t, p], 29 / 5;
    ice::pt0_from_t_ice, rm_teos10_pt0_from_t_ice, rm_teos10_pt0_from_t_ice_f32, [], [t, p], 29 / 5;
    ice::kappa_ice, rm_teos10_kappa_ice, rm_teos10_kappa_ice_f32, [], [t, p], 29 / 5;
    ice::sound_speed_ice, rm_teos10_sound_speed_ice, rm_teos10_sound_speed_ice_f32, [], [t, p], 29 / 5;
    ice::adiabatic_lapse_rate_ice, rm_teos10_adiabatic_lapse_rate_ice, rm_teos10_adiabatic_lapse_rate_ice_f32, [], [t, p], 29 / 5;
    ice::pressure_coefficient_ice, rm_teos10_pressure_coefficient_ice, rm_teos10_pressure_coefficient_ice_f32, [], [t, p], 29 / 5;
    ice::helmholtz_energy_ice, rm_teos10_helmholtz_energy_ice, rm_teos10_helmholtz_energy_ice_f32, [], [t, p], 29 / 5;
    ice::chem_potential_water_ice, rm_teos10_chem_potential_water_ice, rm_teos10_chem_potential_water_ice_f32, [], [t, p], 29 / 5;
    ice::pt_from_t_ice, rm_teos10_pt_from_t_ice, rm_teos10_pt_from_t_ice_f32, [], [t, p, p_ref], 56 / 8;
    ice::t_from_pt0_ice, rm_teos10_t_from_pt0_ice, rm_teos10_t_from_pt0_ice_f32, [], [pt0, p], 29 / 5;
    stability::n_squared, rm_teos10_n_squared, rm_teos10_n_squared_f32, [], [sa1, ct1, p1, sa2, ct2, p2, grav], 32 / 13;
    salinity::sa_from_sp, rm_teos10_sa_from_sp, rm_teos10_sa_from_sp_f32, [], [sp, delta_sa], 15 / 3;
    salinity::sp_from_sa, rm_teos10_sp_from_sa, rm_teos10_sp_from_sa_f32, [], [sa, delta_sa], 12 / 3;
    salinity::sr_from_sp, rm_teos10_sr_from_sp, rm_teos10_sr_from_sp_f32, [], [sp], 7 / 2;
    salinity::sp_from_sr, rm_teos10_sp_from_sr, rm_teos10_sp_from_sr_f32, [], [sr], 7 / 2;
}

fn detail(fill: u8) -> RmTeos10ErrorDetail {
    RmTeos10ErrorDetail {
        code: i32::from(fill),
        set: u32::from(fill),
        expected: u64::from(fill),
        found: u64::from(fill),
        index: u64::from(fill),
        expected_value: f64::from(fill),
        found_value: f64::from(fill),
        field: [core::ffi::c_char::from_ne_bytes([fill]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([fill]); 128],
    }
}

fn compare<T: Replay>(
    result: Result<T, Error>,
    error: &str,
    inputs: &[&str],
    mut call: impl FnMut(*mut T, *mut RmTeos10ErrorDetail) -> i32,
) -> TestResult<Vec<String>> {
    let marker = T::from_f64(-12345.5);
    let mut out = marker;
    let mut actual_detail = detail(85);
    let code = call(&raw mut out, &raw mut actual_detail);
    let mut differences = Vec::new();
    let (expected_code, expected_out, expected_detail) = match &result {
        Ok(value) => (0, *value, detail(0)),
        Err(e) => (
            capi::error_code(e, inputs),
            marker,
            capi::fault_of(e, inputs).detail(),
        ),
    };
    if code != expected_code {
        differences.push(format!("code {code}, expected {expected_code}"));
    }
    if out.bits() != expected_out.bits() {
        differences.push(format!(
            "output bits {:x}, expected {:x}",
            out.bits(),
            expected_out.bits()
        ));
    }
    if actual_detail != expected_detail
        || actual_detail.expected_value.to_bits() != expected_detail.expected_value.to_bits()
        || actual_detail.found_value.to_bits() != expected_detail.found_value.to_bits()
    {
        differences.push(format!(
            "detail {actual_detail:?}, expected {expected_detail:?}"
        ));
    }
    let fixture_code = if let Some(name) = error.strip_prefix("InvalidInput:") {
        if name == "order" || (name == "t" && inputs.contains(&"pt0")) {
            1
        } else {
            let position = inputs
                .iter()
                .position(|&input| input == name)
                .ok_or("unknown input name")?;
            1 + 256 * (i32::try_from(position)? + 1)
        }
    } else {
        assert!(
            matches!(error, "-" | "NoValue"),
            "unknown fixture error {error}"
        );
        if error == "NoValue" { 2 } else { 0 }
    };
    if code != fixture_code {
        differences.push(format!(
            "fixture {error}: code {code}, expected {fixture_code}"
        ));
    }
    if result.is_err() {
        let mut fresh_out = marker;
        let null_code = call(&raw mut fresh_out, ptr::null_mut());
        if null_code != expected_code || fresh_out.bits() != marker.bits() {
            differences.push(format!(
                "null detail: code {null_code}, output {fresh_out:?}"
            ));
        }
    }
    Ok(differences)
}

const ICE_FUNCTIONS: &[&str] = &[
    "entropy_ice",
    "enthalpy_ice",
    "internal_energy_ice",
    "cp_ice",
    "specvol_ice",
    "alpha_wrt_t_ice",
    "kappa_t_ice",
    "pt0_from_t_ice",
];

const ICE2_FUNCTIONS: &[&str] = &[
    "kappa_ice",
    "sound_speed_ice",
    "adiabatic_lapse_rate_ice",
    "pressure_coefficient_ice",
    "helmholtz_energy_ice",
    "chem_potential_water_ice",
    "pt_from_t_ice",
    "t_from_pt0_ice",
];

fn check_counts(
    file: &str,
    counts: &mut BTreeMap<&str, (usize, usize)>,
    group: u8,
) -> TestResult<()> {
    for &(name, expected_rows, expected_errors) in
        COUNTS.iter().filter(|(name, _, _)| match group {
            1 => ICE_FUNCTIONS.contains(name),
            2 => ICE2_FUNCTIONS.contains(name),
            _ => !ICE_FUNCTIONS.contains(name) && !ICE2_FUNCTIONS.contains(name),
        })
    {
        let count = counts.remove(name);
        writeln!(
            std::io::stdout().lock(),
            "{file} {name}: rows/errors {count:?}"
        )?;
        assert_eq!(
            count,
            Some((expected_rows, expected_errors)),
            "{file} {name}"
        );
    }
    assert!(counts.is_empty(), "{file}: unknown functions {counts:?}");
    Ok(())
}

struct FixtureColumns {
    function: usize,
    error: usize,
    variant: Option<usize>,
    arg_cols: Vec<usize>,
    group: u8,
}

fn fixture_columns(file: &str, columns: &[&str]) -> TestResult<FixtureColumns> {
    let col = |name: &str| {
        columns
            .iter()
            .position(|&column| column == name)
            .ok_or("missing column")
    };
    let ice = file.starts_with("ice_props");
    let group = if file.starts_with("ice_props2") {
        2
    } else {
        u8::from(ice)
    };
    let (function, error) = (col("function")?, col("error")?);
    let variant = if ice { None } else { Some(col("variant")?) };
    let arg_cols: Vec<_> = (1..=if group == 2 {
        3
    } else if ice {
        2
    } else {
        7
    })
        .map(|i| col(&format!("a{i}")))
        .collect::<Result<_, _>>()?;
    Ok(FixtureColumns {
        function,
        error,
        variant,
        arg_cols,
        group,
    })
}

fn replay<T: Replay>(file: &str, text: &str) -> TestResult<()>
where
    T::Err: core::fmt::Debug,
{
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing columns")?.split('\t').collect();
    let FixtureColumns {
        function,
        error,
        variant,
        arg_cols,
        group,
    } = fixture_columns(file, &columns)?;
    let mut counts = BTreeMap::new();
    let (mut rows, mut invalid, mut no_value, mut skipped) = (0, 0, 0, 0);
    let mut differences = Vec::new();
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), columns.len(), "{file}: malformed row");
        let field = |c| row.get(c).copied().ok_or("missing field");
        let (name, orders, expected_error) = (
            field(function)?,
            variant.map_or(Ok("-"), field)?,
            field(error)?,
        );
        if !COUNTS.iter().any(|(function, _, _)| *function == name) {
            skipped += 1;
            continue;
        }
        let mut args = Vec::new();
        for &c in &arg_cols {
            let value = field(c)?;
            if value != "-" {
                args.push(
                    value
                        .parse::<T>()
                        .map_err(|e| format!("{file}: {value}: {e:?}"))?,
                );
            }
        }
        if group == 2 && name != "pt_from_t_ice" {
            args.pop(); // a3 is an unused fixture placeholder for two-argument functions.
        }
        let errors = usize::from(expected_error != "-");
        rows += 1;
        invalid += usize::from(expected_error.starts_with("InvalidInput:"));
        no_value += usize::from(expected_error == "NoValue");
        let count = counts.entry(name).or_insert((0, 0));
        count.0 += 1;
        count.1 += errors;
        for difference in T::row(name, orders, &args, expected_error)? {
            differences.push(format!(
                "{file} {name} variant={orders} args={args:?}: {difference}"
            ));
        }
    }
    check_counts(file, &mut counts, group)?;
    writeln!(
        std::io::stdout().lock(),
        "{file}: {rows} replayed rows, {skipped} skipped rows, {} error rows ({invalid} InvalidInput, {no_value} NoValue)",
        invalid + no_value
    )?;
    let totals = match group {
        1 => (232, 40, 0),
        2 => (259, 43, 0),
        _ => (4134, 235, 2),
    };
    assert_eq!((rows, invalid, no_value), totals, "{file}");
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    Ok(())
}

#[test]
fn replay_values_f64() {
    replay::<f64>(
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
    )
    .unwrap();
}

#[test]
fn replay_values_f32() {
    replay::<f32>(
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    )
    .unwrap();
}

#[test]
fn replay_ice_f64() {
    replay::<f64>(
        "ice_props.tsv",
        include_str!("../../tests/data/ice_props.tsv"),
    )
    .unwrap();
}

#[test]
fn replay_ice_f32() {
    replay::<f32>(
        "ice_props_f32.tsv",
        include_str!("../../tests/data/ice_props_f32.tsv"),
    )
    .unwrap();
}

#[test]
fn replay_ice2_f64() {
    replay::<f64>(
        "ice_props2.tsv",
        include_str!("../../tests/data/ice_props2.tsv"),
    )
    .unwrap();
}

#[test]
fn replay_ice2_f32() {
    replay::<f32>(
        "ice_props2_f32.tsv",
        include_str!("../../tests/data/ice_props2_f32.tsv"),
    )
    .unwrap();
}

fn null_detail(code: i32, name: &'static str) -> RmTeos10ErrorDetail {
    let mut expected = capi::fault_of(
        &Error::InvalidInput {
            name,
            reason: "the pointer is null",
        },
        &[],
    )
    .detail();
    expected.code = code;
    expected
}

macro_rules! input_checks {
    ($( $ty:ident, $name:ident; )+) => {$(
        fn $name() -> TestResult<()> {
            for (function, temperature) in [
                ("rho_t", "t"), ("cp_t", "t"), ("chem_potential_water_t", "t"), ("rho", "ct"),
                ("ct_from_t", "t"), ("t_from_ct", "ct"), ("pt0_from_t", "t"), ] {
                for (position, field) in [(0, "sa"), (1, temperature), (2, "p")] {
                    let third = if position == 1 {
                        $ty::NEG_INFINITY
                    } else {
                        -1.0
                    };
                    for bad in [$ty::NAN, $ty::INFINITY, third] {
                        let mut args = [35.0, 10.0, 100.0];
                        *args.get_mut(position).ok_or("argument position")? = bad;
                        assert!(<$ty>::row(function, "-", &args, &format!("InvalidInput:{field}"))?
                                .is_empty());
                    }
                }
            }
            assert!(<$ty>::row("pt_from_t", "-", &[35.0, 10.0, 100.0, $ty::NAN], "InvalidInput:p_ref"
               )?.is_empty());
            for ns in 0..=3 {
                for nt in 0..=3 - ns {
                    let np = 3 - ns - nt;
                    assert!(<$ty>::row("gibbs", &format!("{ns},{nt},{np}"), &[35.0, 10.0, 100.0],
                            "InvalidInput:order")?.is_empty());
                }
            }
            for variant in ["2,1", "1,2", "3,0"] {
                assert!(<$ty>::row("gibbs_ice", variant, &[-10.0, 100.0], "InvalidInput:order")?
                        .is_empty());
            }
            for (p2, grav, field) in [(100.0, 9.81, "p2"), (200.0, 0.0, "grav")] {
                assert!(<$ty>::row("n_squared", "-", &[35.0, 10.0, 100.0, 35.1, 9.0, p2, grav],
                        &format!("InvalidInput:{field}"))?.is_empty());
            }
            <$ty>::null_outputs();
            Ok(())
        } )+};
}

input_checks!(f64, input_checks_f64; f32, input_checks_f32;);

#[test]
fn input_checks_both_precisions() -> TestResult<()> {
    input_checks_f64()?;
    input_checks_f32()?;
    Ok(())
}

macro_rules! profile_checks {
    ($( $ty:ident, $module:ident, $profile:ident, $pair:ident; )+) => {$(
        mod $module {
            use super::*;
            fn pairs(sa: &[$ty], ct: &[$ty], p: &[$ty], n2: &[$ty]) {
                for (((sal, temp), press), value) in
                    sa.windows(2).zip(ct.windows(2)).zip(p.windows(2)).zip(n2)
                {
                    let ([s1, s2], [t1, t2], [p1, p2]) = (sal, temp, press) else {
                        continue;
                    };
                    let mut out = -12345.5;
                    let mut actual = detail(85);
                    // SAFETY: outputs are aligned, writable and disjoint.
                    let code = unsafe {
                        capi::$pair(*s1, *t1, *p1, *s2, *t2, *p2, 9.81, &raw mut out, &raw mut actual)
                    };
                    assert_eq!(code, 0);
                    assert_eq!(out.to_bits(), value.to_bits());
                    assert_eq!(actual, detail(0));
                }
            }
            fn profile(n: u8, invalid: bool) -> TestResult<()> {
                let marker: $ty = -12345.5;
                let mut sa: Vec<$ty> = (0..n).map(|i| 34.0 + 0.1 * <$ty>::from(i)).collect();
                let ct: Vec<$ty> = (0..n).map(|i| 15.0 - 1.5 * <$ty>::from(i)).collect();
                let p: Vec<$ty> = (0..n).map(|i| 250.0 * <$ty>::from(i)).collect();
                if invalid {
                    *sa.get_mut(3).ok_or("fourth bottle")? = -1.0;
                }
                let len = sa.len() - 1;
                let (mut expected, mut mid) = (vec![marker; len], vec![marker; len]);
                let result = ricemath_teos10::stability::n_squared_profile(&sa, &ct, &p, 9.81,
                    &mut expected, &mut mid);
                let (code, expected_detail) = if invalid {
                    let e = result.err().ok_or("expected pair error")?;
                    assert!(matches!(e, Error::InvalidInput {
                            name: "sa2", reason: "must be finite and greater than 0"
                        }));
                    assert!(expected.iter().skip(2).chain(mid.iter().skip(2))
                            .all(|v| v.to_bits() == marker.to_bits()));
                    (1, capi::fault_of(&e, &[]).detail())
                } else {
                    result?;
                    (0, detail(0))
                };
                for null in [false, true] {
                    let (mut n2, mut p_mid) = (vec![marker; len], vec![marker; len]);
                    let mut actual = detail(85);
                    let detail_ptr = if null {
                        ptr::null_mut()
                    } else {
                        &raw mut actual
                    };
                    // SAFETY: n readable inputs and n - 1 disjoint writable outputs per array.
                    let got = unsafe {
                        capi::$profile(sa.as_ptr(), ct.as_ptr(), p.as_ptr(), sa.len(), 9.81,
                            n2.as_mut_ptr(), p_mid.as_mut_ptr(), detail_ptr)
                    };
                    assert_eq!(got, code);
                    for (got, want) in n2.iter().chain(&p_mid).zip(expected.iter().chain(&mid)) {
                        assert_eq!(got.to_bits(), want.to_bits());
                    }
                    if !null {
                        assert_eq!(actual, expected_detail);
                    }
                    if !invalid {
                        pairs(&sa, &ct, &p, &n2);
                    }
                }
                Ok(())
            }
            pub(super) fn profiles() -> TestResult<()> {
                for n in [2, 5, 8] {
                    profile(n, false)?;
                }
                for n in [5, 8] {
                    profile(n, true)?;
                }
                Ok(())
            }
            pub(super) fn errors() {
                let inputs = ["sa", "ct", "p", "n", "grav", "n2", "p_mid"];
                let marker: $ty = -12345.5;
                let (sa, ct, p) = ([35.0; 2], [10.0, 9.0], [0.0, 100.0]);
                for (n, null, code) in [
                    (0, "", 257), (1, "", 257), (2, "sa", 260), (2, "ct", 516), (2, "p", 772),
                    (2, "n2", 1540), (2, "p_mid", 1796), ] {
                    let (mut out, mut mid) = ([marker], [marker]);
                    let mut actual = detail(85);
                    let read = |name, pointer| if null == name { ptr::null() } else { pointer };
                    let write = |name, pointer| {
                        if null == name {
                            ptr::null_mut()
                        } else {
                            pointer
                        }
                    };
                    // SAFETY: non-null arrays satisfy lengths; invalid lengths access no arrays.
                    let got = unsafe {
                        capi::$profile(read("sa", sa.as_ptr()), read("ct", ct.as_ptr()),
                            read("p", p.as_ptr()), n, 9.81, write("n2", out.as_mut_ptr()),
                            write("p_mid", mid.as_mut_ptr()), &raw mut actual)
                    };
                    assert_eq!(got, code);
                    let expected = if null.is_empty() {
                        capi::fault_of(&Error::InvalidInput {
                                name: "sa", reason: "must contain at least two bottles",
                            }, &inputs).detail()
                    } else {
                        null_detail(code, null)
                    };
                    assert_eq!(actual, expected);
                    assert_eq!(out.map(<$ty>::to_bits), [marker.to_bits()]);
                    assert_eq!(mid.map(<$ty>::to_bits), [marker.to_bits()]);
                }
            }
        } )+};
}
profile_checks! {
    f64, profile_f64, rm_teos10_n_squared_profile, rm_teos10_n_squared;
    f32, profile_f32, rm_teos10_n_squared_profile_f32, rm_teos10_n_squared_f32;
}

#[test]
fn profile_matches_pairs_and_checks_inputs() -> TestResult<()> {
    profile_f64::profiles()?;
    profile_f32::profiles()?;
    profile_f64::errors();
    profile_f32::errors();
    Ok(())
}

/// Reference rows from the Rust core: precision, function, then the result bits in hex.
static REFERENCE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn record(ty: &str, name: &str, bits: &[u64]) {
    let hex: Vec<String> = bits.iter().map(|b| format!("{b:x}")).collect();
    let mut rows = REFERENCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    rows.push(format!(
        "{ty}\t{}\t{}",
        name.trim_start_matches("rm_teos10_"),
        hex.join(" ")
    ));
}

macro_rules! record_bits {
    ($ty:ident, $name:literal, $values:expr) => {{
        let bits: Vec<u64> = $values.iter().map(|v| u64::from(v.to_bits())).collect();
        record(stringify!($ty), $name, &bits);
    }};
}

/// Rust results of the geostrophy and frazil functions for the Python header test.
macro_rules! record_geo {
    ($ty:ident, $sa:ident, $ct:ident, $p:ident) => {{
        use ricemath_teos10::{frazil, geostrophy};
        let value = geostrophy::coriolis::<$ty>(45.0)?;
        record_bits!($ty, "coriolis", [value]);
        let value = geostrophy::geostrophic_velocity::<$ty>(10.0, 12.0, 50000.0, 45.0)?;
        record_bits!($ty, "geostrophic_velocity", [value]);
        let (a, b, c) = frazil::frazil_ratios_adiabatic::<$ty>(35.0, 100.0, 0.01)?;
        record_bits!($ty, "frazil_ratios_adiabatic", [a, b, c]);
        let (a, b, c) = frazil::frazil_properties::<$ty>(35.0, -20000.0, 100.0)?;
        record_bits!($ty, "frazil_properties", [a, b, c]);
        let (a, b, c) = frazil::frazil_properties_potential::<$ty>(35.0, -20000.0, 100.0)?;
        record_bits!($ty, "frazil_properties_potential", [a, b, c]);
        let mut out: [$ty; 3] = [0.0; 3];
        geostrophy::geo_strf_dyn_height_trapz(&$sa, &$ct, &$p, 0.0, &mut out)?;
        record_bits!($ty, "geo_strf_dyn_height_trapz", out);
        geostrophy::geo_strf_montgomery_trapz(&$sa, &$ct, &$p, 0.0, &mut out)?;
        record_bits!($ty, "geo_strf_montgomery_trapz", out);
    }};
}

macro_rules! pick {
    (f64, $c64:ident, $c32:ident, ($($arg:expr),+)) => { capi::$c64($($arg),+) };
    (f32, $c64:ident, $c32:ident, ($($arg:expr),+)) => { capi::$c32($($arg),+) };
}

/// Calls one scalar header function and compares code, output bits and detail with the core.
macro_rules! same {
    ($ty:ident, $core:path, $c64:ident, $c32:ident, [$($arg:expr),+]) => {{
        let want = $core($($arg),+).map_err(|e| format!("{}: {e}", stringify!($c64)))?;
        let mut out: $ty = -12345.5;
        let mut actual = detail(85);
        // SAFETY: the output and detail pointers are aligned, writable and disjoint.
        let code = unsafe { pick!($ty, $c64, $c32, ($($arg,)+ &raw mut out, &raw mut actual)) };
        assert_eq!(code, 0, "{}", stringify!($c64));
        assert_eq!(out.to_bits(), want.to_bits(), "{}", stringify!($c64));
        assert_eq!(actual, detail(0), "{}", stringify!($c64));
        record(stringify!($ty), stringify!($c64), &[u64::from(want.to_bits())]);
    }};
}

/// Same as `same!` for a function that writes an array of results.
macro_rules! same_array {
    ($ty:ident, $core:path, $c64:ident, $c32:ident, $n:literal, [$($arg:expr),+]) => {{
        let want = $core($($arg),+).map_err(|e| format!("{}: {e}", stringify!($c64)))?;
        let mut out: [$ty; $n] = [-12345.5; $n];
        let mut actual = detail(85);
        // SAFETY: `out` holds the number of results that the function writes.
        let code = unsafe { pick!($ty, $c64, $c32, ($($arg,)+ out.as_mut_ptr(), &raw mut actual)) };
        assert_eq!(code, 0, "{}", stringify!($c64));
        for (got, expected) in out.iter().zip(want.iter()) {
            assert_eq!(got.to_bits(), expected.to_bits(), "{}", stringify!($c64));
        }
        assert_eq!(actual, detail(0), "{}", stringify!($c64));
        let bits: Vec<u64> = want.iter().map(|v| u64::from(v.to_bits())).collect();
        record(stringify!($ty), stringify!($c64), &bits);
    }};
}

macro_rules! header_checks {
    ($( $ty:ident, $name:ident, $part_b:ident, $part_c:ident; )+) => {$(
        fn $name() -> TestResult<()> {
            use ricemath_teos10::{conservative, ct_props};
            let (sa, ct, pt, t, p): ($ty, $ty, $ty, $ty, $ty) = (35.0, 10.0, 10.0, 10.0, 100.0);
            let rho: $ty = 1026.0;
            let entropy: $ty = 100.0;
            let enthalpy: $ty = 100000.0;
            same!($ty, ct_props::sigma1, rm_teos10_sigma1, rm_teos10_sigma1_f32, [sa, ct]);
            same!($ty, ct_props::sigma2, rm_teos10_sigma2, rm_teos10_sigma2_f32, [sa, ct]);
            same!($ty, ct_props::sigma3, rm_teos10_sigma3, rm_teos10_sigma3_f32, [sa, ct]);
            same!($ty, ct_props::sigma4, rm_teos10_sigma4, rm_teos10_sigma4_f32, [sa, ct]);
            same!($ty, ct_props::enthalpy, rm_teos10_enthalpy, rm_teos10_enthalpy_f32, [sa, ct, p]);
            same!($ty, ct_props::internal_energy, rm_teos10_internal_energy,
                rm_teos10_internal_energy_f32, [sa, ct, p]);
            same!($ty, ct_props::kappa, rm_teos10_kappa, rm_teos10_kappa_f32, [sa, ct, p]);
            same!($ty, ct_props::alpha_on_beta, rm_teos10_alpha_on_beta,
                rm_teos10_alpha_on_beta_f32, [sa, ct, p]);
            same!($ty, ct_props::specvol_anom_standard, rm_teos10_specvol_anom_standard,
                rm_teos10_specvol_anom_standard_f32, [sa, ct, p]);
            same!($ty, ct_props::dynamic_enthalpy, rm_teos10_dynamic_enthalpy,
                rm_teos10_dynamic_enthalpy_f32, [sa, ct, p]);
            same!($ty, ct_props::sa_from_rho, rm_teos10_sa_from_rho, rm_teos10_sa_from_rho_f32,
                [rho, ct, p]);
            same!($ty, ct_props::ct_maxdensity, rm_teos10_ct_maxdensity,
                rm_teos10_ct_maxdensity_f32, [sa, p]);
            same!($ty, conservative::entropy_from_pt, rm_teos10_entropy_from_pt,
                rm_teos10_entropy_from_pt_f32, [sa, pt]);
            same!($ty, conservative::pt_from_entropy, rm_teos10_pt_from_entropy,
                rm_teos10_pt_from_entropy_f32, [sa, entropy]);
            same!($ty, conservative::entropy_from_ct, rm_teos10_entropy_from_ct,
                rm_teos10_entropy_from_ct_f32, [sa, ct]);
            same!($ty, conservative::ct_from_entropy, rm_teos10_ct_from_entropy,
                rm_teos10_ct_from_entropy_f32, [sa, entropy]);
            same_array!($ty, conservative::ct_first_derivatives, rm_teos10_ct_first_derivatives,
                rm_teos10_ct_first_derivatives_f32, 2, [sa, pt]);
            same_array!($ty, conservative::ct_first_derivatives_wrt_t,
                rm_teos10_ct_first_derivatives_wrt_t, rm_teos10_ct_first_derivatives_wrt_t_f32,
                3, [sa, t, p]);
            same_array!($ty, conservative::pt_first_derivatives, rm_teos10_pt_first_derivatives,
                rm_teos10_pt_first_derivatives_f32, 2, [sa, ct]);
            same!($ty, conservative::ct_from_enthalpy, rm_teos10_ct_from_enthalpy,
                rm_teos10_ct_from_enthalpy_f32, [sa, enthalpy, p]);
            Ok(())
        }

        fn $part_b() -> TestResult<()> {
            use ricemath_teos10::freezing;
            let (sa, ct, p): ($ty, $ty, $ty) = (35.0, 10.0, 100.0);
            let (t_cold, ct_cold, ct_below, w_ih, t_ih): ($ty, $ty, $ty, $ty, $ty) =
                (-1.0, -1.0, -3.0, 0.01, -10.0);
            same!($ty, freezing::t_freezing_dsa, rm_teos10_t_freezing_dsa,
                rm_teos10_t_freezing_dsa_f32, [sa, p]);
            same!($ty, freezing::t_freezing_dp, rm_teos10_t_freezing_dp,
                rm_teos10_t_freezing_dp_f32, [sa, p]);
            same!($ty, freezing::latentheat_melting, rm_teos10_latentheat_melting,
                rm_teos10_latentheat_melting_f32, [sa, p]);
            same!($ty, freezing::sa_freezing_from_t, rm_teos10_sa_freezing_from_t,
                rm_teos10_sa_freezing_from_t_f32, [t_cold, p]);
            same!($ty, freezing::melting_ice_sa_ct_ratio, rm_teos10_melting_ice_sa_ct_ratio,
                rm_teos10_melting_ice_sa_ct_ratio_f32, [sa, ct, p, t_ih]);
            same!($ty, freezing::melting_ice_equilibrium_sa_ct_ratio,
                rm_teos10_melting_ice_equilibrium_sa_ct_ratio,
                rm_teos10_melting_ice_equilibrium_sa_ct_ratio_f32, [sa, p]);
            {
                let (want_sa, want_ct) = freezing::melting_ice_into_seawater(sa, ct, p, w_ih, t_ih)?;
                let mut out: [$ty; 2] = [-12345.5; 2];
                let mut actual = detail(85);
                // SAFETY: `out` holds the two results of the function.
                let code = unsafe { pick!($ty, rm_teos10_melting_ice_into_seawater,
                    rm_teos10_melting_ice_into_seawater_f32,
                    (sa, ct, p, w_ih, t_ih, out.as_mut_ptr(), &raw mut actual)) };
                assert_eq!(code, 0);
                assert_eq!(out.map(<$ty>::to_bits), [want_sa.to_bits(), want_ct.to_bits()]);
                assert_eq!(actual, detail(0));
                record(stringify!($ty), "melting_ice_into_seawater",
                    &[u64::from(want_sa.to_bits()), u64::from(want_ct.to_bits())]);
            }
            same_array!($ty, freezing::ct_freezing_first_derivatives,
                rm_teos10_ct_freezing_first_derivatives,
                rm_teos10_ct_freezing_first_derivatives_f32, 2, [sa, p]);
            same!($ty, freezing::sa_freezing_from_ct, rm_teos10_sa_freezing_from_ct,
                rm_teos10_sa_freezing_from_ct_f32, [ct_cold, p]);
            same!($ty, freezing::pressure_freezing_ct, rm_teos10_pressure_freezing_ct,
                rm_teos10_pressure_freezing_ct_f32, [sa, ct_below]);
            same!($ty, freezing::pot_enthalpy_ice_freezing, rm_teos10_pot_enthalpy_ice_freezing,
                rm_teos10_pot_enthalpy_ice_freezing_f32, [sa, p]);
            Ok(())
        }

        fn $part_c() -> TestResult<()> {
            use ricemath_teos10::stability;
            let (sa, ct, p): ($ty, $ty, $ty) = (35.0, 10.0, 100.0);
            let (sa2, ct2, p2, grav_lat, depth): ($ty, $ty, $ty, $ty, $ty) =
                (35.1, 9.0, 200.0, 45.0, -100.0);
            same!($ty, stability::turner_angle, rm_teos10_turner_angle,
                rm_teos10_turner_angle_f32, [sa, ct, p, sa2, ct2, p2]);
            same!($ty, stability::stability_ratio, rm_teos10_stability_ratio,
                rm_teos10_stability_ratio_f32, [sa, ct, p, sa2, ct2, p2]);
            same!($ty, stability::grav, rm_teos10_grav, rm_teos10_grav_f32, [grav_lat, depth]);
            {
                let (sas, cts, ps): ([$ty; 3], [$ty; 3], [$ty; 3]) =
                    ([35.0, 35.1, 35.2], [10.0, 9.0, 8.0], [0.0, 100.0, 200.0]);
                let (mut tu, mut rs, mut mid) = ([-12345.5; 2], [-12345.5; 2], [-12345.5; 2]);
                stability::turner_profile(&sas, &cts, &ps, &mut tu, &mut rs, &mut mid)?;
                let (mut c_tu, mut c_rs, mut c_mid) = ([-12345.5; 2], [-12345.5; 2], [-12345.5; 2]);
                let mut actual = detail(85);
                // SAFETY: three readable inputs and two writable outputs per array.
                let code = unsafe { pick!($ty, rm_teos10_turner_profile, rm_teos10_turner_profile_f32,
                    (sas.as_ptr(), cts.as_ptr(), ps.as_ptr(), 3, c_tu.as_mut_ptr(),
                     c_rs.as_mut_ptr(), c_mid.as_mut_ptr(), &raw mut actual)) };
                assert_eq!(code, 0);
                for (got, want) in c_tu.iter().chain(&c_rs).chain(&c_mid)
                    .zip(tu.iter().chain(&rs).chain(&mid))
                {
                    assert_eq!(got.to_bits(), want.to_bits());
                }
                assert_eq!(actual, detail(0));
                let bits: Vec<u64> = tu.iter().chain(&rs).chain(&mid)
                    .map(|v| u64::from(v.to_bits())).collect();
                record(stringify!($ty), "turner_profile", &bits);
                let (mut n2, mut n_mid) = ([-12345.5; 2], [-12345.5; 2]);
                stability::n_squared_profile(&sas, &cts, &ps, 9.81, &mut n2, &mut n_mid)?;
                let bits: Vec<u64> = n2.iter().chain(&n_mid)
                    .map(|v| u64::from(v.to_bits())).collect();
                record(stringify!($ty), "n_squared_profile", &bits);
                record_geo!($ty, sas, cts, ps);
            }
            Ok(())
        } )+};
}

header_checks!(f64, header_f64, header_f64_b, header_f64_c;
    f32, header_f32, header_f32_b, header_f32_c;);

macro_rules! ice_checks {
    ($( $ty:ident, $name:ident; )+) => {$(
        fn $name() -> TestResult<()> {
            use ricemath_teos10::ice;
            let (t, p, p_ref, pt0): ($ty, $ty, $ty, $ty) = (-10.0, 100.0, 0.0, -10.0);
            same!($ty, ice::entropy_ice, rm_teos10_entropy_ice, rm_teos10_entropy_ice_f32, [t, p]);
            same!($ty, ice::enthalpy_ice, rm_teos10_enthalpy_ice, rm_teos10_enthalpy_ice_f32, [t, p]);
            same!($ty, ice::internal_energy_ice, rm_teos10_internal_energy_ice, rm_teos10_internal_energy_ice_f32, [t, p]);
            same!($ty, ice::cp_ice, rm_teos10_cp_ice, rm_teos10_cp_ice_f32, [t, p]);
            same!($ty, ice::specvol_ice, rm_teos10_specvol_ice, rm_teos10_specvol_ice_f32, [t, p]);
            same!($ty, ice::alpha_wrt_t_ice, rm_teos10_alpha_wrt_t_ice, rm_teos10_alpha_wrt_t_ice_f32, [t, p]);
            same!($ty, ice::kappa_t_ice, rm_teos10_kappa_t_ice, rm_teos10_kappa_t_ice_f32, [t, p]);
            same!($ty, ice::pt0_from_t_ice, rm_teos10_pt0_from_t_ice, rm_teos10_pt0_from_t_ice_f32, [t, p]);
            same!($ty, ice::kappa_ice, rm_teos10_kappa_ice, rm_teos10_kappa_ice_f32, [t, p]);
            same!($ty, ice::sound_speed_ice, rm_teos10_sound_speed_ice, rm_teos10_sound_speed_ice_f32, [t, p]);
            same!($ty, ice::adiabatic_lapse_rate_ice, rm_teos10_adiabatic_lapse_rate_ice, rm_teos10_adiabatic_lapse_rate_ice_f32, [t, p]);
            same!($ty, ice::pressure_coefficient_ice, rm_teos10_pressure_coefficient_ice, rm_teos10_pressure_coefficient_ice_f32, [t, p]);
            same!($ty, ice::helmholtz_energy_ice, rm_teos10_helmholtz_energy_ice, rm_teos10_helmholtz_energy_ice_f32, [t, p]);
            same!($ty, ice::chem_potential_water_ice, rm_teos10_chem_potential_water_ice, rm_teos10_chem_potential_water_ice_f32, [t, p]);
            same!($ty, ice::pt_from_t_ice, rm_teos10_pt_from_t_ice, rm_teos10_pt_from_t_ice_f32,
                [t, p, p_ref]);
            same!($ty, ice::t_from_pt0_ice, rm_teos10_t_from_pt0_ice,
                rm_teos10_t_from_pt0_ice_f32, [pt0, p]);
            Ok(())
        } )+};
}

ice_checks!(f64, ice_f64_header; f32, ice_f32_header;);

#[test]
fn every_header_function_matches_the_core() -> TestResult<()> {
    ice_f64_header()?;
    ice_f32_header()?;
    header_f64()?;
    header_f64_b()?;
    header_f64_c()?;
    header_f32()?;
    header_f32_b()?;
    header_f32_c()?;
    write_reference()
}

/// Write the core results and the core error kinds for the Python binding tests to read.
fn write_reference() -> TestResult<()> {
    use ricemath_teos10::conservative;
    // Public solver inputs that the core rejects with NoConvergence (error kind 3).
    let rows = [
        (
            "t_from_ct",
            conservative::t_from_ct(0.0_f64, -100.0, 10000.0).map(|_| ()),
        ),
        (
            "ct_from_t",
            conservative::ct_from_t(0.0_f64, 500.0, 10000.0).map(|_| ()),
        ),
    ];
    let mut lines = REFERENCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    for (name, result) in rows {
        let error = result.err().ok_or("the core must reject the input")?;
        lines.push(format!(
            "error\t{name}\t{}",
            capi::error_code(&error, &[]) & 255
        ));
    }
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/python");
    std::fs::create_dir_all(dir)?;
    std::fs::write(
        format!("{dir}/header_reference.tsv"),
        lines.join("\n") + "\n",
    )?;
    Ok(())
}

macro_rules! solver_error {
    ($name:ident, $ty:ty, $core:path, $binding:path, $temperature:expr) => {
        #[test]
        fn $name() -> TestResult<()> {
            let sa: $ty = 0.0;
            let error = $core(sa, $temperature, 10000.0).expect_err("the public solver must fail");
            assert!(matches!(error, Error::NoConvergence { .. }));
            let mut out: $ty = -12345.5;
            let mut actual = detail(85);
            let code = {
                // SAFETY: output and detail are aligned, writable and disjoint.
                unsafe { $binding(0.0, $temperature, 10000.0, &raw mut out, &raw mut actual) }
            };
            assert_eq!(code, 3);
            assert_eq!(capi::rm_teos10_error_kind(code), 3);
            assert_eq!(actual, capi::fault_of(&error, &["sa", "ct", "p"]).detail());
            assert_eq!(out, -12345.5);
            // SAFETY: the error kind name is a static NUL-terminated string.
            let name = unsafe { core::ffi::CStr::from_ptr(capi::rm_teos10_error_kind_name(code)) };
            assert_eq!(name.to_str()?, "no_convergence");
            Ok(())
        }
    };
}
solver_error!(
    t_from_ct_no_convergence_f64,
    f64,
    ricemath_teos10::conservative::t_from_ct,
    capi::rm_teos10_t_from_ct,
    -100.0
);
solver_error!(
    t_from_ct_no_convergence_f32,
    f32,
    ricemath_teos10::conservative::t_from_ct,
    capi::rm_teos10_t_from_ct_f32,
    -100.0
);
solver_error!(
    ct_from_t_no_convergence_f64,
    f64,
    ricemath_teos10::conservative::ct_from_t,
    capi::rm_teos10_ct_from_t,
    500.0
);
solver_error!(
    ct_from_t_no_convergence_f32,
    f32,
    ricemath_teos10::conservative::ct_from_t,
    capi::rm_teos10_ct_from_t_f32,
    500.0
);

#[test]
fn error_kind_functions_and_no_convergence() -> TestResult<()> {
    for (kind, name) in [
        (0, "ok"),
        (1, "invalid_input"),
        (2, "no_value"),
        (3, "no_convergence"),
        (4, "null_pointer"),
        (5, "panic"),
        (6, "unknown_error"),
    ] {
        // SAFETY: the function returns a static NUL-terminated string.
        let text = unsafe { core::ffi::CStr::from_ptr(capi::rm_teos10_error_kind_name(kind)) };
        assert_eq!(text.to_str()?, name);
    }
    // SAFETY: the function returns a static NUL-terminated string.
    let version = unsafe { core::ffi::CStr::from_ptr(capi::rm_teos10_version()) };
    assert_eq!(version.to_str()?, ricemath_teos10::VERSION);
    Ok(())
}
