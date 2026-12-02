//! Replay every scalar C fixture against the Rust core, including error details.

use core::ptr;
use core::str::FromStr;
use ricemath_teos10::{Error, Float};
use ricemath_teos10_capi::{self as capi, RmTeos10ErrorDetail};
use std::collections::BTreeMap;

trait Replay: Float + FromStr {
    fn bits(self) -> u64;
    fn row(function: &str, variant: &str, args: &[Self], error: &str) -> Vec<String>;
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
            fn row(function: &str, variant: &str, args: &[Self], error: &str) -> Vec<String> {
                match function {
                    $(stringify!($function) => {
                        let mut values = args.iter().copied();
                        $(let $arg = values.next().unwrap();)+
                        assert!(values.next().is_none(), "extra arguments: {function}");
                        let mut orders = variant.split(',');
                        $(let $order = orders.next().unwrap().parse::<u32>().unwrap();)*
                        assert!(variant == "-" || orders.next().is_none(), "extra orders");
                        let inputs = &[$(stringify!($order),)* $(stringify!($arg)),+];
                        let core = ricemath_teos10::$module::$function($($order,)* $($arg),+);
                        compare(core, error, inputs, |out, detail| {
                            // SAFETY: compare supplies disjoint, aligned writable outputs or null detail.
                            unsafe { functions!(@call $ty, $c64, $c32,
                                ($($order,)* $($arg,)+ out, detail)) }
                        })
                    },)+
                    _ => vec![format!("unknown function {function}")],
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
    core: Result<T, Error>,
    error: &str,
    inputs: &[&str],
    mut call: impl FnMut(*mut T, *mut RmTeos10ErrorDetail) -> i32,
) -> Vec<String> {
    let marker = T::from_f64(-12345.5);
    let mut out = marker;
    let mut actual_detail = detail(85);
    let code = call(&mut out, &mut actual_detail);
    let mut differences = Vec::new();
    let (expected_code, expected_out, expected_detail) = match &core {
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
        if name == "order" {
            1
        } else {
            let position = inputs.iter().position(|&input| input == name).unwrap();
            1 + 256 * (i32::try_from(position).unwrap() + 1)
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
    if core.is_err() {
        let mut fresh_out = marker;
        let null_code = call(&mut fresh_out, ptr::null_mut());
        if null_code != expected_code || fresh_out.bits() != marker.bits() {
            differences.push(format!(
                "null detail: code {null_code}, output {fresh_out:?}"
            ));
        }
    }
    differences
}

fn replay<T: Replay>(file: &str, text: &str)
where
    T::Err: core::fmt::Debug,
{
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name: &str| columns.iter().position(|&column| column == name).unwrap();
    let (function, variant, error) = (col("function"), col("variant"), col("error"));
    let arg_cols: Vec<_> = (1..=7).map(|i| col(&format!("a{i}"))).collect();
    let mut counts = BTreeMap::new();
    let (mut rows, mut invalid, mut no_value) = (0, 0, 0);
    let mut differences = Vec::new();
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), columns.len(), "{file}: malformed row");
        let args: Vec<T> = arg_cols
            .iter()
            .map(|&c| row[c])
            .filter(|&a| a != "-")
            .map(|a| a.parse::<T>().unwrap())
            .collect();
        let errors = usize::from(row[error] != "-");
        rows += 1;
        invalid += usize::from(row[error].starts_with("InvalidInput:"));
        no_value += usize::from(row[error] == "NoValue");
        let count = counts.entry(row[function]).or_insert((0, 0));
        count.0 += 1;
        count.1 += errors;
        for difference in T::row(row[function], row[variant], &args, row[error]) {
            differences.push(format!(
                "{file} {} variant={} args={args:?}: {difference}",
                row[function], row[variant]
            ));
        }
    }
    for &(name, expected_rows, expected_errors) in COUNTS {
        let count = counts.remove(name);
        println!("{file} {name}: rows/errors {count:?}");
        assert_eq!(
            count,
            Some((expected_rows, expected_errors)),
            "{file} {name}"
        );
    }
    assert!(counts.is_empty(), "{file}: unknown functions {counts:?}");
    println!(
        "{file}: {rows} replayed rows, {} error rows ({invalid} InvalidInput, {no_value} NoValue)",
        invalid + no_value
    );
    assert_eq!((rows, invalid, no_value), (4134, 235, 2), "{file}");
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
}

#[test]
fn replay_values_f64() {
    replay::<f64>(
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
    );
}

#[test]
fn replay_values_f32() {
    replay::<f32>(
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    );
}
